use super::*;
use cosmos_api::{AlgebraicProjection, Disk, QuadraticBranch, create_point_set_i32, union_disks};

const X: Frame<'static> = Frame::from_integers([0,0],[1,0]);
const OBLIQUE: Frame<'static> = Frame::from_integers([1,3],[1,1]);

#[test]
fn preserves_the_two_quadratic_branches_with_a_nonzero_center() {
    // 两端 2±√2 均为正，端点的正负不能代替根项支号。
    let disk = union_disks(&[Disk {center:p(5,3),diameter_nm:4}]).unwrap();
    let original = disk.project_onto_line(OBLIQUE).unwrap();
    let direct = AlgebraicRegion::offset_region(&disk,0).unwrap().project_onto_line(OBLIQUE).unwrap();
    let (image,cost) = original.to_algebraic_with_cost(CancellationToken::empty())
        .expect("应无损转写普通投影的两个二次端点");
    assert_eq!(cost.projected_edge_count,0);
    assert_eq!(cost.result_allocation_bytes,image.allocation_bytes());
    let row = original.interval(0).unwrap();
    assert!(matches!(row.start.radical(),Some((QuadraticBranch::Negative,_))));
    assert!(matches!(row.end.radical(),Some((QuadraticBranch::Positive,_))));
    drop((disk,original));
    let row = image.interval(0).unwrap();
    assert_eq!(row.start.compare_integer(0).unwrap(),Greater);
    assert_eq!(row.start.compare_integer(1).unwrap(),Less);
    assert_eq!(row.end.compare_integer(3).unwrap(),Greater);
    assert_eq!(row.end.compare_integer(4).unwrap(),Less);
    let expected = direct.interval(0).unwrap();
    assert_eq!(row.start.compare(expected.start).unwrap(),Equal);
    assert_eq!(row.end.compare(expected.end).unwrap(),Equal);
    assert_eq!(image.compare_gap_nm(&direct,0).unwrap(),Some(Equal));
}

#[test]
fn high_degree_material_and_ordinary_points_can_share_a_parameter_axis() {
    let material = cap().project_onto_line(X).unwrap();
    let dots = create_point_set_i32(&[RawPoint32::new(8,3),RawPoint32::new(13,1)]).unwrap();
    let ordinary = X.project_points(&dots).unwrap();
    let image = ordinary.to_algebraic().unwrap();
    drop((ordinary,dots));
    assert_eq!(image.gap_count(),1);
    let gap = image.gap(0).unwrap();
    assert_eq!(gap.start.compare_integer(8).unwrap(),Equal);
    assert_eq!(gap.end.compare_integer(13).unwrap(),Equal);
    assert_eq!(material.compare_gap_nm(&image,1).unwrap(),Some(Greater));
    assert_eq!(image.compare_gap_nm(&material,2).unwrap(),Some(Less));
    let span = material.closest_span(&image).unwrap();
    let all = image.unite(&material).unwrap();
    let common = image.intersect(&material).unwrap();
    assert!(common.is_empty());
    assert_eq!(all.interval_count(),3);
    let row = span.interval(0).unwrap();
    assert_eq!(row.start.compare(material.interval(0).unwrap().end).unwrap(),Equal);
    assert_eq!(row.end.compare_integer(8).unwrap(),Equal);
    assert!(all.interval(1).unwrap().is_point && all.interval(2).unwrap().is_point);
}

#[test]
fn wide_anchor_and_direction_survive_empty_and_nonempty_publication() {
    let zero = rational(&[], &[1]);
    let q = rational(&[1], &[0,0,0,0,0,1]);
    let f = Frame::from_limbs([q,zero],[q,zero]);
    let empty: AlgebraicProjection = f.project_points(&create_point_set_i32(&[]).unwrap()).unwrap()
        .to_algebraic().unwrap();
    assert!(empty.is_empty());
    assert_eq!(empty.frame().unwrap().origin[0].denominator_limbs(),q.denominator);
    assert_eq!(empty.frame().unwrap().direction[0].denominator_limbs(),q.denominator);
    let ordinary = Region::rectangle([0,1],[1,3]).unwrap().project_onto_line(f).unwrap();
    let state = CancellationState::new();
    state.request_cancel();
    let error = ordinary.to_algebraic_with_cancel(state.token()).err().unwrap();
    assert_eq!((error.code,error.stage),(ErrorCode::Cancelled,Some(ErrorStage::InputValidation)));
    let lifted = ordinary.to_algebraic().unwrap();
    drop(ordinary);
    let row = lifted.interval(0).unwrap();
    assert_eq!(row.start.compare_integer(-1).unwrap(),Equal);
    assert_eq!(row.end.compare_integer(i64::MAX).unwrap(),Greater);
    assert_eq!(lifted.compare_gap_nm(&empty,0).unwrap(),None);
    let restored = lifted.reframe(X).unwrap();
    let interval = restored.interval(0).unwrap();
    assert_eq!(interval.start.compare_integer(0).unwrap(),Equal);
    assert_eq!(interval.end.compare_integer(1).unwrap(),Equal);
}
