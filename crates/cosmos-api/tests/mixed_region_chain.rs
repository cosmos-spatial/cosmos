#![forbid(unsafe_code)]

use cosmos_api::{
    AlgebraicRegion, MixedRegionInstruction as Step, Region, RegionBooleanOperation::*,
    evaluate_mixed_region_chain, relate_regions,
};

fn strip(x: i32, u: i32) -> Region { Region::rectangle([x, 0], [u, 6]).unwrap() }

#[test]
fn subtract_then_plate_back_inside_the_gap_differs_from_the_reverse() {
    let board = strip(0, 20);
    let cut = AlgebraicRegion::offset_region(&strip(4, 16), 0).unwrap();
    let pad = strip(8, 10);
    let remove = Step { operation: Difference, operand: (&cut).into() };
    let plate = Step { operation: Union, operand: (&pad).into() };
    let a = evaluate_mixed_region_chain(&board, &[remove, plate])
        .expect("应依次扣槽再补回岛");
    let b = evaluate_mixed_region_chain(&board, &[plate, remove]).unwrap();
    let expected = cosmos_api::unite_regions(&[&strip(0, 4), &strip(16, 20)]).unwrap();
    let with_island = cosmos_api::unite(&expected, &pad).unwrap();
    drop((board, cut, pad));
    assert!(relate_regions(&a, &with_island).unwrap().same_set());
    assert!(relate_regions(&b, &expected).unwrap().same_set());
    assert!(!relate_regions(&a, &b).unwrap().same_set());
}

use cosmos_api::{
    CancellationState, ClearanceSupport, ErrorCode, ErrorStage, Point, RawPoint32,
    RegionBooleanOperation, RegionInstruction, RegionRef, RoundSupport, difference,
    evaluate_mixed_region_chain_with_cancel, evaluate_region_chain, union_round_supports,
};

fn step<'a>(operation: RegionBooleanOperation, operand: impl Into<RegionRef<'a>>) -> Step<'a> {
    Step { operation, operand: operand.into() }
}

fn same<'a>(a: &'a AlgebraicRegion, b: impl Into<RegionRef<'a>>) {
    assert!(relate_regions(a, b).unwrap().same_set());
}

#[test]
fn zero_net_wall_between_equal_depths_can_be_an_actual_output_edge() {
    let left = strip(-5, 0);
    let right = AlgebraicRegion::offset_region(&strip(0, 5), 0).unwrap();
    let board = strip(-5, 5);
    same(&evaluate_mixed_region_chain(&left, &[step(Difference, &right)]).unwrap(), &left);
    same(&evaluate_mixed_region_chain(&right, &[step(Difference, &left)]).unwrap(), &right);
    same(&evaluate_mixed_region_chain(&right, &[step(SymmetricDifference, &left)]).unwrap(), &board);
    assert!(evaluate_mixed_region_chain(&left, &[step(Intersection, &right)]).unwrap().is_empty());
}

#[test]
fn every_prefix_agrees_with_the_ordinary_chain_for_aliases_and_equal_owners() {
    let seed = Region::rectangle([0, 0], [12, 10]).unwrap();
    let a = Region::rectangle([2, -2], [8, 14]).unwrap();
    let equal = Region::rectangle([2, -2], [8, 14]).unwrap();
    let b = strip(-4, 9);
    let c = Region::rectangle([1, -1], [11, 9]).unwrap();
    let ins = [
        (Difference, &a), (Union, &b), (SymmetricDifference, &equal), (Intersection, &c),
        (SymmetricDifference, &a), (Union, &seed), (Difference, &seed), (SymmetricDifference, &b),
    ];
    let ordinary = ins.map(|(operation, operand)| RegionInstruction { operation, operand });
    let mixed = ins.map(|(op, value)| step(op, value));
    for i in 0..=ins.len() {
        let expected = evaluate_region_chain(&seed, &ordinary[..i]).unwrap();
        let result = evaluate_mixed_region_chain(&seed, &mixed[..i]).unwrap();
        same(&result, &expected);
    }
}

#[test]
fn nested_shells_keep_absolute_membership_across_disconnected_boundaries() {
    let square = |r: i32| Region::rectangle([-r, -r], [r, r]).unwrap();
    let (board, opening, plug, eye) = (square(30), square(24), square(17), square(9));
    let shell = difference(&board, &opening).unwrap();
    let annulus = difference(&plug, &eye).unwrap();
    let island = square(3);
    let far = strip(50, 60);
    let material = cosmos_api::unite_regions(&[&shell, &annulus, &island, &far]).unwrap();
    let middle = AlgebraicRegion::offset_region(&annulus, 0).unwrap();
    let cap = AlgebraicRegion::offset_region(&opening, 0).unwrap();
    let result = evaluate_mixed_region_chain(&board, &[
        step(Union, &far), step(Difference, &cap), step(SymmetricDifference, &middle), step(Union, &island),
    ]).unwrap();
    same(&result, &material);
    // 同时含四层边界的操作数，下一次“与”须继承孔与外部的真实初值。
    same(&evaluate_mixed_region_chain(&result, &[step(Intersection, &cap)]).unwrap(),
        &cosmos_api::unite(&annulus, &island).unwrap());
}

fn p([x, y]: [i32; 2]) -> Point { Point::try_from_i32(RawPoint32::new(x, y)).unwrap() }

#[test]
fn non_rational_circle_and_chord_agree_with_successive_exact_boolean_outputs() {
    let disk = union_round_supports(&[RoundSupport {
        support: ClearanceSupport::Circle { center: p([0, 0]), through: p([2, 2]) }, diameter_nm: 8,
    }]).unwrap();
    let window = Region::rectangle([-9, 1], [9, 9]).unwrap();
    let dot = union_round_supports(&[RoundSupport {
        support: ClearanceSupport::Point(p([1, 2])), diameter_nm: 7,
    }]).unwrap();
    let gate = Region::rectangle([-3, -6], [0, 7]).unwrap();
    let cap = AlgebraicRegion::intersect((&disk, &window)).unwrap();
    let mixed = AlgebraicRegion::symmetric_difference((&cap, &dot)).unwrap();
    let expected = AlgebraicRegion::difference((&mixed, &gate)).unwrap();
    let result = evaluate_mixed_region_chain(&disk, &[
        step(Intersection, &window), step(SymmetricDifference, &dot), step(Difference, &gate),
    ]).unwrap();
    let reuse = evaluate_mixed_region_chain(&cap, &[step(SymmetricDifference, &dot), step(Difference, &gate)]).unwrap();
    drop((disk, window, dot, cap, mixed, gate));
    same(&result, &expected);
    same(&reuse, &expected);
    assert!(!result.is_empty());
    assert!(AlgebraicRegion::symmetric_difference((&reuse, &result)).unwrap().is_empty());
    assert!(!result.measure(32).unwrap().area().unwrap().lower_numerator.is_empty());
}

#[test]
fn tangent_and_empty_intersection_reset_even_when_the_operand_has_no_edges() {
    let disk = |x| union_round_supports(&[RoundSupport {
        support: ClearanceSupport::Point(p([x, 0])), diameter_nm: 5,
    }]).unwrap();
    let (a, b) = (disk(0), disk(5));
    let empty = cosmos_api::unite_regions(&[]).unwrap();
    let zero = AlgebraicRegion::offset_region(&empty, 0).unwrap();
    same(&evaluate_mixed_region_chain(&a, &[]).unwrap(), &a);
    assert!(evaluate_mixed_region_chain(&a, &[step(Intersection, &b)]).unwrap().is_empty());
    assert!(evaluate_mixed_region_chain(&zero, &[step(Union, &empty)]).unwrap().is_empty());
    same(&evaluate_mixed_region_chain(&a, &[
        step(Intersection, &zero), step(Union, &b), step(Difference, &empty),
    ]).unwrap(), &b);
    same(&evaluate_mixed_region_chain(&empty, &[
        step(Union, &a), step(Intersection, &empty), step(SymmetricDifference, &b),
    ]).unwrap(), &b);
    let stop = CancellationState::new();
    stop.request_cancel();
    struct Unread;
    impl From<Unread> for RegionRef<'static> {
        fn from(_: Unread) -> Self { panic!("已取消时不应读取种子") }
    }
    let e = evaluate_mixed_region_chain_with_cancel(Unread, &[], stop.token()).err().unwrap();
    assert_eq!((e.code, e.stage), (ErrorCode::Cancelled, Some(ErrorStage::InputValidation)));
    let e = evaluate_mixed_region_chain_with_cancel(&empty, &[], stop.token()).err().unwrap();
    assert_eq!((e.code, e.stage), (ErrorCode::Cancelled, Some(ErrorStage::InputValidation)));
}

#[test]
fn many_aliases_do_not_erase_the_order_of_a_single_cut() {
    let seed = strip(-10, 10);
    let mask = AlgebraicRegion::offset_region(&strip(-3, 3), 1).unwrap();
    let mut steps = [step(SymmetricDifference, &mask); 257];
    steps[128] = step(Difference, &mask);
    same(&evaluate_mixed_region_chain(&seed, &steps).unwrap(),
        &AlgebraicRegion::difference((&seed, &mask)).unwrap());
    steps[127] = step(Union, &mask);
    steps[128] = step(SymmetricDifference, &mask);
    steps[129] = step(Difference, &mask);
    same(&evaluate_mixed_region_chain(&seed, &steps).unwrap(),
        &AlgebraicRegion::unite((&seed, &mask)).unwrap());
}
