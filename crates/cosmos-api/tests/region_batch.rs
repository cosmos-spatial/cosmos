#![forbid(unsafe_code)]

use cosmos_api::{
    CancellationState, ErrorCode, Region, RegionBooleanOperation::{Difference, Union},
    RegionInstruction, evaluate_region_chain, evaluate_region_chain_with_cancel, intersect_regions,
    symmetric_difference, symmetric_difference_regions, unite_regions,
};


fn same(actual: &Region, expected: &Region) {
    assert!(symmetric_difference(actual, expected).unwrap().is_empty());
}

#[test]
fn empty_batches_repeated_roles_and_ordered_difference() {
    let area = Region::rectangle([0, 0], [10, 10]).unwrap();
    let slot = Region::rectangle([3, 3], [7, 7]).unwrap();
    let peer = Region::rectangle([10, 0], [20, 10]).unwrap();
    assert!(unite_regions(&[]).unwrap().is_empty());
    assert!(symmetric_difference_regions(&[]).unwrap().is_empty());
    assert_eq!(intersect_regions(&[]).err().unwrap().code, ErrorCode::ContractMismatch);
    same(&unite_regions(&[&area, &area, &slot]).unwrap(), &area);
    same(&intersect_regions(&[&area, &area, &slot]).unwrap(), &slot);
    assert!(intersect_regions(&[&area, &peer]).unwrap().is_empty());
    assert!(symmetric_difference_regions(&[&area, &area]).unwrap().is_empty());
    same(&symmetric_difference_regions(&[&area, &area, &slot]).unwrap(), &slot);
    same(&evaluate_region_chain(&area, &[]).unwrap(), &area);

    let subtract_then_add = [
        RegionInstruction { operation: Difference, operand: &slot },
        RegionInstruction { operation: Union, operand: &slot },
    ];
    let add_then_subtract = [
        RegionInstruction { operation: Union, operand: &slot },
        RegionInstruction { operation: Difference, operand: &slot },
    ];
    same(&evaluate_region_chain(&area, &subtract_then_add).unwrap(), &area);
    let cut = evaluate_region_chain(&area, &add_then_subtract).unwrap();
    assert_eq!((cut.walk_count(), cut.edge_count()), (2, 8));
    same(&cut, &cosmos_api::difference(&area, &slot).unwrap());
    let state = CancellationState::new();
    state.request_cancel();
    assert_eq!(evaluate_region_chain_with_cancel(&area, &add_then_subtract, state.token()).err().unwrap().code, ErrorCode::Cancelled);
}

#[test]
fn analytic_tangency_and_holes_survive_multiple_input_selection() {
    use cosmos_api::{ArcDirection::Counterclockwise, DirectedFragment::Arc};
    let disk = |x| {
        let center = [x, 0];
        let [left, right] = [[x - 5, 0], [x + 5, 0]];
        let contour = [[left, right], [right, left]].map(|[start, end]| Arc {
            start, end, center, direction: Counterclockwise,
        });
        Region::from_directed_boundaries(&[&contour]).unwrap()
    };
    let a = disk(0);
    let b = disk(10);
    let frame = Region::rectangle([-10, -10], [20, 10]).unwrap();
    assert!(intersect_regions(&[&a, &b, &frame]).unwrap().is_empty());
    let union = unite_regions(&[&a, &b]).unwrap();
    assert_eq!((union.walk_count(), union.edge_count(), union.point_count()), (2, 4, 3));
    same(&union, &symmetric_difference_regions(&[&a, &b, &a, &a]).unwrap());
    let steps = [
        RegionInstruction { operation: Difference, operand: &a },
        RegionInstruction { operation: Difference, operand: &b },
    ];
    let holes = evaluate_region_chain(&frame, &steps).unwrap();
    same(&holes, &cosmos_api::difference(&frame, &union).unwrap());
}
