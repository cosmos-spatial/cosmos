use cosmos_api::{
    AlgebraicBoundaryPieceView as View, AlgebraicRegion, ClearanceSupport, DirectedFragment,
    AlgebraicScalarPart::{Constant, Weight}, ArcDirection,
    CancellationState, ErrorCode, ErrorStage, Point as InputPoint, RawPoint32, Region,
    RegionIntersectionDimension::{Area, Curve, Empty, Point}, RoundSupport,
    intersect_ordinary, union_round_supports, unite, with_exact_export,
};

fn line(y: i32, d: u32) -> AlgebraicRegion {
    union_round_supports(&[RoundSupport {
        support: ClearanceSupport::Fragment(DirectedFragment::Segment { start: [0,y], end: [10,y] }),
        diameter_nm: d,
    }]).unwrap()
}

#[test]
fn empty_regular_intersection_still_has_a_shared_edge() {
    let a = line(0, 3);
    let b = line(4, 5);
    assert!(AlgebraicRegion::intersect((&a, &b)).unwrap().is_empty());
    let common = AlgebraicRegion::intersect_ordinary((&a, &b)).expect("相邻异宽直段须保留共边");
    assert_eq!(common.dimension(), Curve);
    assert!(common.area().is_empty() && common.isolated_points().is_empty());
    assert_eq!(common.contact_curves().len(), 1);
    let Some(View::Segment(shared)) = common.contact_curves().piece(0) else { panic!("应为闭直段") };
    for ([x,y], expected) in shared.endpoints.into_iter().zip([0,10]) {
        values::integer(x, expected);
        rational(y, 3, 2);
    }
    assert!(common.contact_curves().piece(1).is_none());
}

fn p(x: i32, y: i32) -> InputPoint { InputPoint::try_from_i32(RawPoint32::new(x,y)).unwrap() }

// 直接比较完整根式与目标有理数。相切时根号内可能为零，外根权重仍可非零。
#[path="general_erosion/values.rs"]
mod values;
use values::rational;

#[test]
fn all_three_dimensions_transfer_together_and_can_be_dropped_separately() {
    let rect = |x, y, u, v| Region::rectangle([x,y], [u,v]).unwrap();
    let a = rect(0,0,30,4);
    let b = unite(&rect(0,2,5,6), &rect(10,4,16,8)).unwrap();
    let b = unite(&b, &rect(30,4,32,6)).unwrap();
    let expected = intersect_ordinary(&a, &b).unwrap();
    let actual = AlgebraicRegion::offset_region(&a, 0).unwrap();
    let result = AlgebraicRegion::intersect_ordinary((&b, &actual)).unwrap();
    let reversed = AlgebraicRegion::intersect_ordinary((&actual, &b)).unwrap();
    drop((a,b,actual));
    for common in [result, reversed] {
        assert_eq!(common.dimension(), Area);
        let (area, curves, points) = common.into_parts();
        assert!(AlgebraicRegion::symmetric_difference((&area, expected.area())).unwrap().is_empty());
        drop(area);
        assert_eq!((curves.len(), points.len()), (1,1));
        let Some(View::Segment(s)) = curves.piece(0) else { panic!("须保留直边") };
        for ([x,y], want) in s.endpoints.into_iter().zip([10,16]) {
            rational(x, want, 1);
            rational(y, 4, 1);
        }
        drop(curves);
        let [x,y] = points.point(0).unwrap();
        rational(x, 30, 1);
        rational(y, 4, 1);
        assert!(points.point(1).is_none());
    }
}

#[test]
fn shared_segment_stops_at_the_area_and_has_no_duplicate_endpoint() {
    let a = Region::rectangle([0,0],[10,4]).unwrap();
    let b = unite(&Region::rectangle([0,4],[10,8]).unwrap(), &Region::rectangle([4,2],[6,5]).unwrap()).unwrap();
    let b = AlgebraicRegion::offset_region(&b, 0).unwrap();
    let common = AlgebraicRegion::intersect_ordinary((&a,&b)).unwrap();
    assert_eq!(common.dimension(), Area);
    assert!(common.isolated_points().is_empty());
    assert_eq!(common.contact_curves().len(), 2);
    let mut spans = [false; 2];
    for j in 0..2 {
        let Some(View::Segment(seg)) = common.contact_curves().piece(j) else { panic!("直边") };
        let [[x,y],[u,v]] = seg.endpoints;
        rational(y, 4, 1);
        rational(v, 4, 1);
        let side = usize::from(x.coefficient(Constant,0).unwrap().sign() != 0);
        rational(x, [0,6][side], 1);
        rational(u, [4,10][side], 1);
        spans[side] = true;
    }
    assert_eq!(spans, [true,true]);
}

#[test]
fn hole_and_exterior_contacts_keep_non_rational_circles() {
    let ring = union_round_supports(&[RoundSupport {
        support: ClearanceSupport::Circle { center: p(0,0), through: p(3,3) }, diameter_nm: 2,
    }]).unwrap();
    assert!(ring.try_to_region().unwrap().is_none());
    let window = Region::rectangle([-10,-10],[10,10]).unwrap();
    let negative = AlgebraicRegion::difference((&window,&ring)).unwrap();
    let count = with_exact_export(|| AlgebraicRegion::intersect_ordinary((&negative,&ring)), |common| {
        assert_eq!(common.dimension(), Curve);
        assert!(common.isolated_points().is_empty());
        let pieces = common.contact_curves();
        for i in 0..pieces.len() {
            let Some(View::Arc(arc)) = pieces.piece(i) else { panic!("应全部为解析圆弧") };
            assert!(matches!(arc.direction, ArcDirection::Counterclockwise));
            assert!(arc.radius_squared.source_root_count() > 0);
        }
        Ok(pieces.len())
    }).unwrap();
    assert_eq!(count, 8);
}

#[test]
fn only_external_tangencies_are_isolated_and_sorted() {
    let pad = |x,y| RoundSupport { support: ClearanceSupport::Point(p(x,y)), diameter_nm: 3 };
    let a = union_round_supports(&[pad(10,0), pad(0,0)]).unwrap();
    let b = union_round_supports(&[pad(13,0), pad(3,0)]).unwrap();
    let contact = AlgebraicRegion::intersect_ordinary((&a,&b)).unwrap();
    assert_eq!(contact.dimension(), Point);
    assert_eq!(contact.isolated_points().len(), 2);
    for (i,n) in [3,23].into_iter().enumerate() {
        let [x,y] = contact.isolated_points().point(i).unwrap();
        rational(x, n, 2);
        rational(y, 0, 1);
    }
    let same = AlgebraicRegion::intersect_ordinary((&a,&a)).unwrap();
    assert_eq!(same.dimension(), Area);
    assert!(same.contact_curves().is_empty() && same.isolated_points().is_empty());
    assert!(AlgebraicRegion::symmetric_difference((&a, same.area())).unwrap().is_empty());
}

#[test]
fn empty_and_cancelled_queries_are_distinct() {
    let empty = union_round_supports(&[]).unwrap();
    let other = line(0, 3);
    let state = CancellationState::new();
    state.request_cancel();
    for pair in [(&empty,&empty), (&other,&empty), (&empty,&other)] {
        let result = AlgebraicRegion::intersect_ordinary(pair).unwrap();
        assert_eq!(result.dimension(), Empty);
        assert!(result.is_empty());
        let err = AlgebraicRegion::intersect_ordinary_with_cancel(pair, state.token()).err().unwrap();
        assert_eq!((err.code,err.stage), (ErrorCode::Cancelled,Some(ErrorStage::InputValidation)));
    }
}

#[test]
fn clipped_algebraic_circle_keeps_quartic_contact_endpoints() {
    // 半径为 4+2√2。裁到 x≥1 后，与互补材料恰好共享一段过最右点的圆弧。
    let disk = union_round_supports(&[RoundSupport {
        support: ClearanceSupport::Circle { center: p(0,0), through: p(2,2) }, diameter_nm: 8,
    }]).unwrap();
    let window = Region::rectangle([1,-8],[8,8]).unwrap();
    let outside = AlgebraicRegion::difference((&window, &disk)).unwrap();
    let contact = AlgebraicRegion::intersect_ordinary((&disk, &outside)).unwrap();
    drop((disk, outside, window));
    assert_eq!(contact.dimension(), Curve);
    assert!(contact.isolated_points().is_empty());
    let arcs = contact.contact_curves();
    assert_eq!(arcs.len(), 2);
    let mut found = [false; 2];
    for i in 0..arcs.len() {
        let Some(View::Arc(arc)) = arcs.piece(i) else { panic!("接触须为圆弧") };
        assert!(matches!(arc.direction, ArcDirection::Counterclockwise));
        for (side, [x,y]) in arc.endpoints.into_iter().enumerate() {
            // 最右极点无外根项，两个切口的纵坐标分别为 ±√(23+16√2)。
            if y.coefficient(Weight,0).unwrap().sign() != 0 {
                values::integer(x,1);
                values::quartic(y,side == 1);
                found[side] = true;
            }
        }
    }
    assert_eq!(found, [true,true]);
}
