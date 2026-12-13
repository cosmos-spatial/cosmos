use cosmos_api::{
    AlgebraicDistanceGeometry as Geo, AlgebraicRegion, ClearanceSupport, ContourClosure::Open,
    DirectedContour, DirectedFragment, DistanceGeometry, Point, RawPoint32, RoundSupport,
    WireIntersectionDimension as D, WireSet, nearest_algebraic_points, union_round_supports,
};
use core::cmp::Ordering;

fn p(x:i32,y:i32) -> Point { Point::try_from_i32(RawPoint32::new(x,y)).unwrap() }
fn disk(diameter_nm:u32) -> AlgebraicRegion {
    union_round_supports(&[RoundSupport { support:ClearanceSupport::Point(p(0,0)),diameter_nm }]).unwrap()
}
fn line(start:[i32;2],end:[i32;2]) -> DirectedFragment { DirectedFragment::Segment { start,end } }
fn wire(edges:&[DirectedFragment]) -> WireSet {
    let contours:Vec<_> = edges.iter().map(|e| DirectedContour {
        fragments:core::slice::from_ref(e),closure:Open,
    }).collect();
    WireSet::from_directed_contours(&contours).unwrap()
}

#[test]
fn external_tangency_is_a_single_independent_point() {
    let w = wire(&[line([-8,5],[8,5])]);
    let r = disk(10);
    let result = w.intersect_algebraic_region_ordinary(&r).expect("普通交须保留一个真实切点");
    assert!(w.intersect_algebraic_region(&r).unwrap().is_empty());
    assert!(!w.difference_algebraic_region(&r).unwrap().is_empty());
    drop((w,r));
    assert_eq!(result.dimension(),D::PointsOnly);
    let (curves,points) = result.into_parts();
    assert!(curves.is_empty());
    assert_eq!(points.len(),1);
    let actual = Geo::PointView(points.point(0).unwrap());
    let distance = nearest_algebraic_points(actual,DistanceGeometry::Point(p(0,5)).into()).unwrap().unwrap();
    assert_eq!(distance.distance_nm().compare_integer_nm(0).unwrap(),Ordering::Equal);
}

use cosmos_api::{
    AlgebraicBoundaryPieceView as View, AlgebraicContactCurves, ArcDirection, CancellationState, ErrorCode,
    ErrorStage, Region, RegionBooleanOperation as Op, boolean_round_supports, with_exact_export,
};

fn segment(curves:&AlgebraicContactCurves,i:usize,expected:[[i32;2];2]) {
    let Some(View::Segment(s)) = curves.piece(i) else { panic!("直段必须保留") };
    for (point,[x,y]) in s.endpoints.into_iter().zip(expected) {
        let result = nearest_algebraic_points(Geo::PointView(point),DistanceGeometry::Point(p(x,y)).into())
            .unwrap().unwrap();
        assert_eq!(result.distance_nm().compare_integer_nm(0).unwrap(),Ordering::Equal);
    }
}

#[test]
fn a_wire_through_a_hole_has_two_kept_parts_and_three_outside_parts() {
    let region = AlgebraicRegion::difference((&disk(20),&disk(8))).unwrap();
    let w = wire(&[line([-14,0],[14,0]),line([14,0],[-14,0])]);
    let ordinary = w.intersect_algebraic_region_ordinary(&region).unwrap();
    assert!(ordinary.isolated_points().is_empty());
    let clipped = w.intersect_algebraic_region(&region).unwrap();
    for pieces in [&clipped,ordinary.curves()] {
        assert_eq!(pieces.len(),2);
        segment(pieces,0,[[-10,0],[-4,0]]);
        segment(pieces,1,[[4,0],[10,0]]);
    }
    let out = w.difference_algebraic_region(&region).unwrap();
    assert_eq!(out.len(),3);
    segment(&out,0,[[-14,0],[-10,0]]);
    segment(&out,1,[[-4,0],[4,0]]);
    segment(&out,2,[[10,0],[14,0]]);
}

fn circle(r:i32) -> [DirectedFragment;2] {
    let (a,b) = ([-r,0],[r,0]);
    [[a,b],[b,a]].map(|[start,end]| DirectedFragment::Arc {
        start,end,center:[0,0],direction:ArcDirection::Clockwise,
    })
}

#[test]
fn coincident_hole_wall_is_included_but_a_closed_loop_in_the_void_has_no_fill() {
    let region = AlgebraicRegion::difference((&disk(20),&disk(8))).unwrap();
    let wall = wire(&circle(4));
    let kept = wall.intersect_algebraic_region_ordinary(&region).unwrap();
    assert!(kept.isolated_points().is_empty());
    assert_eq!(kept.dimension(),D::Curve);
    assert!(wall.difference_algebraic_region(&region).unwrap().is_empty());
    for i in 0..kept.curves().len() {
        let Some(View::Arc(a)) = kept.curves().piece(i) else { panic!("保留弧") };
        assert!(matches!(a.direction,ArcDirection::Counterclockwise));
    }
    let inner = wire(&circle(2));
    assert!(inner.intersect_algebraic_region_ordinary(&region).unwrap().is_empty());
    assert!(!inner.difference_algebraic_region(&region).unwrap().is_empty());
    let within = wire(&[line([-1,6],[2,6])]);
    assert_eq!(within.intersect_algebraic_region(&region).unwrap().len(),1);
    assert!(within.difference_algebraic_region(&region).unwrap().is_empty());
}

#[test]
fn a_shared_endpoint_is_not_an_extra_isolated_point() {
    let r = AlgebraicRegion::offset_region(&Region::rectangle([0,0],[10,8]).unwrap(),0).unwrap();
    let segments = [
        line([-1,0],[12,0]),line([0,-3],[0,4]),line([-3,-3],[0,0]),
        line([5,9],[5,8]),line([6,10],[5,8]),line([5,8],[5,9]),
    ];
    let w = wire(&segments);
    let result = with_exact_export(|| w.intersect_algebraic_region_ordinary(&r),|v| {
        assert_eq!(v.curves().len(),2);
        assert_eq!(v.isolated_points().len(),1);
        let d = nearest_algebraic_points(Geo::PointView(v.isolated_points().point(0).unwrap()),
            DistanceGeometry::Point(p(5,8)).into())?.unwrap();
        assert_eq!(d.distance_nm().compare_integer_nm(0)?,Ordering::Equal);
        Ok(v.dimension())
    }).unwrap();
    assert_eq!(result,D::Curve);
}

#[test]
fn compact_arcs_and_irrational_carriers_keep_exact_cuts() {
    let v = [p(-5,-3),p(5,-3),p(5,3),p(-5,3)];
    let compact = AlgebraicRegion::offset_convex_polygon(&v,2).unwrap();
    let horizontal = wire(&[line([-12,0],[12,0])]);
    segment(&horizontal.intersect_algebraic_region(&compact).unwrap(),0,[[-7,0],[7,0]]);
    let inset = AlgebraicRegion::inset_convex_polygon(&v,1).unwrap();
    segment(&horizontal.intersect_algebraic_region(&inset).unwrap(),0,[[-4,0],[4,0]]);
    let ring = RoundSupport {
        support:ClearanceSupport::Circle { center:p(0,0),through:p(3,3) },diameter_nm:2,
    };
    let region = boolean_round_supports(&[ring],&[],Op::Union).unwrap();
    let cuts = wire(&[line([-12,1],[12,1])]).intersect_algebraic_region(&region).unwrap();
    drop(region);
    assert_eq!(cuts.len(),2);
    for i in 0..2 {
        let Some(View::Segment(s)) = cuts.piece(i) else { panic!("原线") };
        for point in s.endpoints {
            let d = nearest_algebraic_points(Geo::PointView(point),DistanceGeometry::Point(p(0,0)).into())
                .unwrap().unwrap();
            let low = if d.distance_nm().compare_integer_nm(4).unwrap()==Ordering::Less { 3 } else { 5 };
            assert_eq!(d.distance_nm().compare_integer_nm(low).unwrap(),Ordering::Greater);
            assert_eq!(d.distance_nm().compare_integer_nm(low+1).unwrap(),Ordering::Less);
        }
    }
}

#[test]
fn empty_material_and_cancellation_are_not_the_same() {
    let empty = union_round_supports(&[]).unwrap();
    let w = wire(&[line([1,1],[4,2])]);
    assert!(w.intersect_algebraic_region_ordinary(&empty).unwrap().is_empty());
    segment(&w.difference_algebraic_region(&empty).unwrap(),0,[[1,1],[4,2]]);
    let none = wire(&[]);
    assert!(none.difference_algebraic_region(&disk(6)).unwrap().is_empty());
    let state = CancellationState::new();
    state.request_cancel();
    let e = none.intersect_algebraic_region_ordinary_with_cancel(&empty,state.token()).err().unwrap();
    assert_eq!((e.code,e.stage),(ErrorCode::Cancelled,Some(ErrorStage::InputValidation)));
}
