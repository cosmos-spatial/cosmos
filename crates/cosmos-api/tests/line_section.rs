#![forbid(unsafe_code)]

use core::cmp::Ordering::Equal;
use cosmos_api::{
    AlgebraicProjection, AlgebraicRegion, CancellationToken, LineProjectionFrame as Frame, Region,
    difference, unite,
};

const NONE: CancellationToken<'static> = CancellationToken::empty();
const X: Frame<'static> = Frame::from_integers([0,0],[1,0]);

fn rows(image: &AlgebraicProjection, expected: &[(i64,i64)]) {
    assert_eq!(image.interval_count(),expected.len());
    for (i,&(a,b)) in expected.iter().enumerate() {
        let row = image.interval(i).unwrap();
        assert_eq!(row.start.compare_integer(a).unwrap(),Equal);
        assert_eq!(row.end.compare_integer(b).unwrap(),Equal);
        assert_eq!(row.is_point,a==b);
    }
}

#[test]
fn a_cut_exposes_holes_and_islands_under_the_same_projection() {
    let rect = |x:i32,y:i32| Region::rectangle([-x,-y],[x,y]).unwrap();
    let ring = difference(&rect(10,6),&rect(6,3)).unwrap();
    let region = unite(&ring,&rect(2,1)).unwrap();
    let algebraic = AlgebraicRegion::offset_region(&region,0).unwrap();
    rows(&region.project_onto_line(X).unwrap().to_algebraic().unwrap(),&[(-10,10)]);
    let (actual,cost) = region.section_on_line_with_cost(X,NONE)
        .expect("直线截面应保留孔和岛");
    assert_eq!(cost.projected_edge_count,12);
    assert_eq!(cost.result_allocation_bytes,actual.allocation_bytes());
    let raised = algebraic.section_on_line(X).unwrap();
    let above = Frame::from_integers([0,7],[1,0]);
    assert!(region.section_on_line(above).unwrap().is_empty());
    let wall = Frame::from_integers([0,3],[1,0]);
    rows(&region.section_on_line(wall).unwrap(),&[(-10,10)]);
    drop((region,algebraic));
    for image in [actual,raised] {
        rows(&image,&[(-10,-6),(-2,2),(6,10)]);
    }
}

use core::cmp::Ordering::{Greater,Less};
use cosmos_api::{
    CancellationState, ClearanceSupport, ContourClosure, DirectedContour, DirectedFragment, Disk,
    ErrorCode, ErrorStage, IntegerSign, Point, ProjectionRational, RawPoint32, RoundSupport,
    WireSet, union_disks, union_round_supports,
};

fn p(x:i32, y:i32) -> Point { Point::try_from_i32(RawPoint32::new(x,y)).unwrap() }

fn disk(x:i32,y:i32,r:u32) -> Region {
    union_disks(&[Disk {center:p(x,y),diameter_nm:2*r}]).unwrap()
}

fn wire(start:[i32;2], end:[i32;2]) -> WireSet {
    let line = [DirectedFragment::Segment { start,end }];
    WireSet::from_directed_contours(&[DirectedContour {
        fragments:&line, closure:ContourClosure::Open,
    }]).unwrap()
}

fn same(left:&AlgebraicProjection, right:&AlgebraicProjection) {
    assert_eq!(left.interval_count(),right.interval_count());
    for i in 0..left.interval_count() {
        let a = left.interval(i).unwrap();
        let b = right.interval(i).unwrap();
        assert_eq!(a.start.compare(b.start).unwrap(),Equal);
        assert_eq!(a.end.compare(b.end).unwrap(),Equal);
        assert_eq!(a.is_point,b.is_point);
    }
}

#[test]
fn tangent_arc_endpoints_and_hole_walls_have_closed_set_semantics() {
    let ring = difference(&disk(0,0,5),&disk(0,0,3)).unwrap();
    let both = unite(&ring,&disk(9,3,3)).unwrap();
    let image = both.section_on_line(X).unwrap();
    rows(&image,&[(-5,-3),(3,5),(9,9)]);
    let line = wire([-16,0],[16,0]);
    let ordinary = line.intersect_region_ordinary(&both).unwrap();
    same(&image,&ordinary.project_onto_line(X).unwrap().to_algebraic().unwrap());
    // 内弧相切只接触孔壁，不能在闭材料中切出空隙。外弧相切保留唯一点。
    for (y,extent) in [(-5,0),(-3,4),(3,4),(5,0)] {
        let axis = Frame::from_integers([0,y],[1,0]);
        rows(&ring.section_on_line(axis).unwrap(),&[(-extent,extent)]);
    }
    let vertical = Frame::from_integers([-5,0],[0,-1]);
    rows(&ring.section_on_line(vertical).unwrap(),&[(0,0)]);
}

#[test]
fn opposite_normal_sides_at_a_shared_vertex_are_resolved_together() {
    let left = Region::rectangle([-4,-4],[0,0]).unwrap();
    let right = Region::rectangle([0,0],[6,6]).unwrap();
    let pair = unite(&left,&right).unwrap();
    // 两条边在同一参数换侧，整条轴上均连续，斜穿也不可人为断成两行。
    rows(&pair.section_on_line(X).unwrap(),&[(-4,6)]);
    let through = Frame::from_integers([0,0],[-2,-2]);
    rows(&pair.section_on_line(through).unwrap(),&[(-3,2)]);
    let touch = Frame::from_integers([0,0],[1,-1]);
    rows(&pair.section_on_line(touch).unwrap(),&[(0,0)]);
    for (frame,a,b) in [(through,[-12,-12],[12,12]),(touch,[-12,12],[12,-12])] {
        let reference = wire(a,b).intersect_region_ordinary(&pair).unwrap();
        same(&pair.section_on_line(frame).unwrap(),&reference.project_onto_line(frame).unwrap().to_algebraic().unwrap());
    }
}

#[test]
fn a_quartic_chord_matches_the_finite_section_and_keeps_its_own_frame() {
    // 半径 4+√8，截线 y=1。端点横坐标的绝对值为 √(23+16√2)。
    let material = union_round_supports(&[RoundSupport {
        support:ClearanceSupport::Circle {center:p(0,0),through:p(2,2)},diameter_nm:8,
    }]).unwrap();
    let result = {
        let zero = ProjectionRational {sign:IntegerSign::Zero,numerator:&[],denominator:&[1]};
        let one = ProjectionRational {sign:IntegerSign::Positive,numerator:&[1],denominator:&[1]};
        let den = [1_000_000];
        let tiny = ProjectionRational {denominator:&den,..one};
        let f = Frame::from_limbs([zero,one],[tiny,zero]);
        let measured = material.section_on_line(f).unwrap();
        let finite = wire([-10,1],[10,1]).intersect_algebraic_region_ordinary(&material).unwrap();
        same(&measured,&finite.project_onto_line(f).unwrap());
        measured
    };
    drop(material);
    assert_eq!(result.frame().unwrap().direction[0].denominator_limbs(),&[1_000_000]);
    let chord = result.interval(0).unwrap();
    // 整数平方验界，确保没有先栅格化。
    let compare = |n:u128| ((n*n-23*10u128.pow(12)).pow(2)).cmp(&(512*10u128.pow(24)));
    assert_eq!((compare(6_754_806),compare(6_754_807)),(Less,Greater));
    assert_eq!(chord.start.compare_integer(-6_754_807).unwrap(),Greater);
    assert_eq!(chord.start.compare_integer(-6_754_806).unwrap(),Less);
    assert_eq!(chord.end.compare_integer(6_754_806).unwrap(),Greater);
    assert_eq!(chord.end.compare_integer(6_754_807).unwrap(),Less);
    let reversed = result.reframe(Frame::from_integers([0,1],[-1,0])).unwrap();
    let span = result.closest_span(&reversed.reframe(result.frame().unwrap().as_frame()).unwrap()).unwrap();
    assert_eq!(span.interval(0).unwrap().start.compare(chord.start).unwrap(),Equal);
    assert!(span.interval(0).unwrap().is_point);
    let length = result.measure_length(24).unwrap();
    assert!(!length.length().unwrap().lower_numerator.is_empty());
}

#[test]
fn empty_material_checks_the_frame_and_observes_cancellation() {
    let empty = union_disks(&[]).unwrap();
    let algebraic = union_round_supports(&[]).unwrap();
    let axis = Frame::from_integers([-5,7],[-1,2]);
    let invalid = Frame::from_integers([0,0],[0,0]);
    for image in [empty.section_on_line(axis).unwrap(),algebraic.section_on_line(axis).unwrap()] {
        assert!(image.is_empty());
        assert_eq!(image.frame().unwrap().origin[0].sign(),-1);
    }
    for e in [empty.section_on_line(invalid),algebraic.section_on_line(invalid)] {
        let error = e.err().unwrap();
        assert_eq!((error.code,error.stage),(ErrorCode::ContractMismatch,Some(ErrorStage::InputValidation)));
    }
    let state = CancellationState::new();
    state.request_cancel();
    let err = algebraic.section_on_line_with_cancel(invalid,state.token()).err().unwrap();
    assert_eq!((err.code,err.stage),(ErrorCode::Cancelled,Some(ErrorStage::InputValidation)));
}

#[test]
fn compact_offset_handles_arc_to_line_tangencies_and_an_oblique_cut() {
    let shape = [p(0,0),p(6,0),p(6,4),p(0,4)];
    let rounded = AlgebraicRegion::offset_convex_polygon(&shape,1).unwrap();
    let reverse = Frame::from_integers([0,5],[-1,0]);
    let lower = Frame::from_integers([0,-1],[1,0]);
    rows(&rounded.section_on_line(reverse).unwrap(),&[(-6,0)]);
    rows(&rounded.section_on_line(lower).unwrap(),&[(0,6)]);
    rows(&rounded.section_on_line(X).unwrap(),&[(-1,7)]);
    let f = Frame::from_integers([0,0],[3,4]);
    let actual = rounded.section_on_line(f).unwrap();
    let finite = wire([-12,-16],[12,16]).intersect_algebraic_region_ordinary(&rounded).unwrap();
    same(&actual,&finite.project_onto_line(f).unwrap());
    let back = Frame::from_integers([3,4],[-3,-4]);
    same(&actual.reframe(back).unwrap(),&rounded.section_on_line(back).unwrap());
}
