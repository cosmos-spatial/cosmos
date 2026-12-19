#![forbid(unsafe_code)]

use core::cmp::Ordering::{Equal,Greater,Less};
use cosmos_api::{
    Disk, LineProjectionFrame as Frame, Point, ProjectionMinimum as Minimum, RawPoint32, Region,
    ProjectionWidthKind::{InternalGap,Occupied}, difference, union_disks,
};

const X: Frame<'static> = Frame::from_integers([0,0],[1,0]);

fn point(x:i32,y:i32) -> Point { Point::try_from_i32(RawPoint32::new(x,y)).unwrap() }

#[test]
fn a_hole_has_two_tied_chords_and_one_gap_but_the_projection_covers_it() {
    let plane = Region::rectangle([-8,-5],[8,5]).unwrap();
    let hole = union_disks(&[Disk {center:point(0,0),diameter_nm:6}]).unwrap();
    let material = difference(&plane,&hole).unwrap();
    let projected = material.project_onto_line(X).unwrap();
    let cut = material.section_on_line(X).unwrap();
    drop(material);
    let both = Minimum {first_index:0,tie_count:2,order:Equal};
    assert_eq!(cut.compare_minimum_width_nm(Occupied,5).unwrap(),Some(both));
    let gap = cut.compare_minimum_width_nm(InternalGap,7).unwrap().unwrap();
    assert_eq!(gap,Minimum {first_index:0,tie_count:1,order:Less});
    let limits = cut.gap(gap.first_index).unwrap();
    assert_eq!(limits.start.compare_integer(-3).unwrap(),Equal);
    assert_eq!(limits.end.compare_integer(3).unwrap(),Equal);
    assert_eq!(projected.compare_minimum_width_nm(InternalGap,6).unwrap(),None);
    assert_eq!(projected.compare_minimum_width_nm(Occupied,15).unwrap(),
        Some(Minimum {first_index:0,tie_count:1,order:Greater}));
}

use cosmos_api::{
    CancellationState, CancellationToken, ClearanceSupport, ErrorCode, ErrorStage, IntegerSign, ProjectionRational,
    RoundSupport, create_point_set_i32, union_round_supports, unite,
};

#[test]
fn isolated_points_split_gaps_and_do_not_make_a_false_zero_width() {
    let dots = create_point_set_i32(&[RawPoint32::new(0,0),RawPoint32::new(5,0),RawPoint32::new(10,0)]).unwrap();
    let frame = Frame::from_integers([1,0],[5,0]);
    let ordinary = frame.project_points(&dots).unwrap();
    let exact = ordinary.to_algebraic().unwrap();
    let expected = Some(Minimum {first_index:0,tie_count:2,order:Equal});
    assert_eq!(ordinary.compare_minimum_width_nm(Occupied,0).unwrap(),None);
    assert_eq!(exact.compare_minimum_width_nm(Occupied,1).unwrap(),None);
    assert_eq!(ordinary.compare_minimum_width_nm(InternalGap,5).unwrap(),expected);
    assert_eq!(exact.compare_minimum_width_nm(InternalGap,5).unwrap(),expected);
    let pads = union_disks(&[
        Disk {center:point(0,0),diameter_nm:4},Disk {center:point(3,1),diameter_nm:2},
        Disk {center:point(8,0),diameter_nm:4},
    ]).unwrap();
    // [-2,2]、{3}、[6,10]。相切点分隔 1 和 3 nm 两个内部间隙。
    let section = pads.section_on_line(frame).unwrap();
    assert!(section.interval(1).unwrap().is_point);
    assert_eq!(section.compare_minimum_width_nm(Occupied,4).unwrap(),
        Some(Minimum {first_index:0,tie_count:2,order:Equal}));
    assert_eq!(section.compare_minimum_width_nm(InternalGap,1).unwrap(),
        Some(Minimum {first_index:0,tie_count:1,order:Equal}));
    let back = section.reframe(Frame::from_integers([10,0],[-2,0])).unwrap();
    assert_eq!(back.compare_minimum_width_nm(InternalGap,1).unwrap(),
        Some(Minimum {first_index:1,tie_count:1,order:Equal}));
}

#[test]
fn later_minimum_replaces_previous_ties_and_reverse_changes_the_first_member() {
    let rect = |a,b| Region::rectangle([a,0],[b,1]).unwrap();
    let area = unite(&unite(&rect(0,4),&rect(8,12)).unwrap(),&unite(&rect(15,17),&rect(20,22)).unwrap()).unwrap();
    let image = area.project_onto_line(X).unwrap();
    let back = image.reframe(Frame::from_integers([0,0],[-3,0])).unwrap();
    for (kind,limit,i) in [(Occupied,2,2),(InternalGap,3,1)] {
        for (p,index) in [(&image,i),(&back,0)] {
            let best = Some(Minimum {first_index:index,tie_count:2,order:Equal});
            assert_eq!(p.compare_minimum_width_nm(kind,limit).unwrap(),best);
            assert_eq!(p.to_algebraic().unwrap().compare_minimum_width_nm(kind,limit).unwrap(),best);
        }
    }
}

#[test]
fn ordinary_quadratic_and_high_degree_sections_compare_in_physical_units() {
    let circles = union_disks(&[
        Disk {center:point(5,3),diameter_nm:4},Disk {center:point(15,13),diameter_nm:4},
    ]).unwrap();
    let pair = circles.project_onto_line(Frame::from_integers([1,3],[1,1])).unwrap();
    // 两圆中心相距 10√2，半径均为 2。参数端点均含非零有理中心和平方根。
    for (kind,threshold,tie_count,order) in [
        (Occupied,4,2,Equal),(InternalGap,10,1,Greater),(InternalGap,11,1,Less),(Occupied,u64::MAX,2,Less),
    ] {
        let expected = Some(Minimum {first_index:0,tie_count,order});
        assert_eq!(pair.compare_minimum_width_nm(kind,threshold).unwrap(),expected);
        assert_eq!(pair.to_algebraic().unwrap().compare_minimum_width_nm(kind,threshold).unwrap(),expected);
    }
    let copper = union_round_supports(&[RoundSupport {
        support:ClearanceSupport::Circle {center:point(0,0),through:point(2,2)},diameter_nm:8,
    }]).unwrap();
    // 半径 √8+4，截线 y=1。整弦 2√(23+16√2) 严格介于 13 和 14 纳米。
    let chord = copper.section_on_line(Frame::from_integers([1,1],[7,0])).unwrap();
    for (limit,order) in [(13,Greater),(14,Less)] {
        assert_eq!(chord.compare_minimum_width_nm(Occupied,limit).unwrap(),
            Some(Minimum {first_index:0,tie_count:1,order}));
    }
}

#[test]
fn the_two_sides_of_a_sub_ulp_gap_are_distinct() {
    let z = ProjectionRational {sign:IntegerSign::Zero,numerator:&[],denominator:&[1]};
    let one = ProjectionRational {sign:IntegerSign::Positive,numerator:&[1],denominator:&[1]};
    let epsilon = ProjectionRational {denominator:&[0,0,0,16],..one};
    let f = Frame::from_limbs([z;2],[one,epsilon]);
    // 两个相邻距离为 (3±4ε)/√(1+ε²)。ε=2^−100，第二个严格更小。
    let points = create_point_set_i32(&[RawPoint32::new(0,0),RawPoint32::new(3,4),RawPoint32::new(6,0)]).unwrap();
    let p = f.project_points(&points).unwrap();
    let expected = Some(Minimum {first_index:1,tie_count:1,order:Less});
    assert_eq!(p.compare_minimum_width_nm(InternalGap,3).unwrap(),expected);
    assert_eq!(p.to_algebraic().unwrap().compare_minimum_width_nm(InternalGap,3).unwrap(),expected);
}

#[test]
fn empty_inputs_and_cancellation_keep_inline_results_distinct() {
    let r = Region::rectangle([0,0],[1,1]).unwrap();
    let cut = r.section_on_line(Frame::from_integers([0,3],[1,0])).unwrap();
    let ordinary = difference(&r,&r).unwrap().project_onto_line(X).unwrap();
    let state = CancellationState::new();
    for kind in [Occupied,InternalGap] {
        assert_eq!(ordinary.compare_minimum_width_nm(kind,0).unwrap(),None);
        let (v,c) = cut.compare_minimum_width_nm_with_cost(kind,0,CancellationToken::empty()).unwrap();
        assert_eq!((v,c.projected_edge_count,c.result_allocation_bytes),(None,0,0));
    }
    state.request_cancel();
    let e = ordinary.compare_minimum_width_nm_with_cancel(Occupied,7,state.token()).unwrap_err();
    assert_eq!((e.code,e.stage),(ErrorCode::Cancelled,Some(ErrorStage::InputValidation)));
    assert_eq!(cut.compare_minimum_width_nm_with_cancel(InternalGap,7,state.token()).unwrap_err().code,ErrorCode::Cancelled);
}
