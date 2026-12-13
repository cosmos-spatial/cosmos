use cosmos_api::{
    AlgebraicRegion, Region, RegionCoverage::*, region_coverage, relate_regions, unite,
};

fn strip(x: i32, u: i32) -> Region { Region::rectangle([x, 0], [u, 6]).unwrap() }

#[test]
fn exactly_two_omits_the_triple_strip_and_both_single_layers() {
    let a = strip(0, 8);
    let b = AlgebraicRegion::offset_region(&strip(2, 10), 0).unwrap();
    let c = strip(4, 12);
    let expected = unite(&strip(2, 4), &strip(8, 10)).unwrap();
    let result = region_coverage(&[(&a).into(), (&b).into(), (&c).into()], Exactly(2))
        .expect("必须返回恰好覆盖两次的两个条带");
    assert!(relate_regions(&result, &expected).unwrap().same_set());
}

use cosmos_api::{
    CancellationState, ErrorCode, ErrorStage, Point, RawPoint32, RegionRef, difference,
    intersect_regions, region_coverage_with_cancel, symmetric_difference_regions, unite_regions,
};

fn same(a: &AlgebraicRegion, b: &Region) {
    assert!(relate_regions(a, b).unwrap().same_set());
}

#[test]
fn ordinary_batch_reference_including_aliased_and_distinct_equal_inputs() {
    let a = Region::rectangle([0, 0], [12, 10]).unwrap();
    let b = Region::rectangle([3, -2], [14, 7]).unwrap();
    let c = Region::rectangle([6, 4], [19, 13]).unwrap();
    let d = Region::rectangle([3, -2], [14, 7]).unwrap();
    let areas = [&a, &b, &c, &a, &d];
    let inputs = areas.map(RegionRef::from);
    same(&region_coverage(&inputs, AtLeast(1)).unwrap(), &unite_regions(&areas).unwrap());
    same(&region_coverage(&inputs, AtLeast(5)).unwrap(), &intersect_regions(&areas).unwrap());
    same(&region_coverage(&inputs, Odd).unwrap(), &symmetric_difference_regions(&areas).unwrap());
    let mut swapped = inputs;
    swapped.reverse();
    for rule in [Exactly(2), AtLeast(4), Odd] {
        let x = region_coverage(&swapped, rule).unwrap();
        let y = region_coverage(&inputs, rule).unwrap();
        assert!(AlgebraicRegion::symmetric_difference((&x, &y)).unwrap().is_empty());
    }
}

#[test]
fn common_wall_has_unit_depth_on_both_sides_until_one_input_repeats() {
    let a = strip(0, 5);
    let right = strip(5, 9);
    let b = AlgebraicRegion::offset_region(&right, 0).unwrap();
    let wall = [(&a).into(), (&b).into()];
    same(&region_coverage(&wall, Exactly(1)).unwrap(), &strip(0, 9));
    assert!(region_coverage(&wall, AtLeast(2)).unwrap().is_empty());
    let heavier = [wall[1], wall[0], wall[1]];
    same(&region_coverage(&heavier, Odd).unwrap(), &a);
    same(&region_coverage(&heavier, Exactly(2)).unwrap(), &right);
    let corner = Region::rectangle([5, 6], [9, 12]).unwrap();
    assert!(region_coverage(&[wall[0], (&corner).into()], AtLeast(2)).unwrap().is_empty());
}

#[test]
fn hole_and_island_inherit_depth_from_the_surrounding_component() {
    let hull = Region::rectangle([-10, -10], [10, 10]).unwrap();
    let hole = Region::rectangle([-6, -6], [6, 6]).unwrap();
    let island = Region::rectangle([-3, -3], [3, 3]).unwrap();
    let perforated = unite(&difference(&hull, &hole).unwrap(), &island).unwrap();
    let mask = AlgebraicRegion::offset_region(&perforated, 0).unwrap();
    let inputs = [(&hull).into(), (&mask).into(), (&mask).into()];
    same(&region_coverage(&inputs, Exactly(3)).unwrap(), &perforated);
    same(&region_coverage(&inputs, Exactly(1)).unwrap(), &difference(&hole, &island).unwrap());
    assert!(region_coverage(&inputs, Exactly(2)).unwrap().is_empty());
    same(&region_coverage(&inputs, Odd).unwrap(), &hull);
}

#[test]
fn quartic_cuts_are_reusable_after_all_inputs_drop() {
    let point = |[x, y]: [i32; 2]| Point::try_from_i32(RawPoint32::new(x, y)).unwrap();
    let a = AlgebraicRegion::offset_convex_polygon(&[[0, 0], [10, 0], [0, 10]].map(point), 1).unwrap();
    let b = AlgebraicRegion::offset_convex_polygon(&[[0, 0], [8, 0], [0, 16]].map(point), 1).unwrap();
    let frame = Region::rectangle([-2, -2], [12, 18]).unwrap();
    let inputs = [(&a).into(), (&frame).into(), (&b).into()];
    let overlap = region_coverage(&inputs, Exactly(3)).unwrap();
    let rest = region_coverage(&inputs, Exactly(2)).unwrap();
    let expected = AlgebraicRegion::intersect((&a, &b)).unwrap();
    let union = AlgebraicRegion::unite((&a, &b)).unwrap();
    drop((a, b, frame));
    assert!(relate_regions(&overlap, &expected).unwrap().same_set());
    let rebuilt = region_coverage(&[(&rest).into(), (&overlap).into()], AtLeast(1)).unwrap();
    assert!(relate_regions(&rebuilt, &union).unwrap().same_set());
    assert!(AlgebraicRegion::intersect((&rest, &overlap)).unwrap().is_empty());
}

#[test]
fn empty_inputs_invalid_thresholds_and_early_cancel() {
    let empty = unite_regions(&[]).unwrap();
    let other = AlgebraicRegion::offset_region(&empty, 0).unwrap();
    let none = [(&empty).into(), (&other).into()];
    for rule in [AtLeast(1), Exactly(1), Odd] {
        assert!(region_coverage(&[], rule).unwrap().is_empty());
        assert!(region_coverage(&none, rule).unwrap().is_empty());
    }
    for rule in [AtLeast(0), Exactly(0)] {
        assert_eq!(region_coverage(&[], rule).err().unwrap().code, ErrorCode::ContractMismatch);
    }
    let region = strip(0, 4);
    for rule in [Exactly(usize::MAX), AtLeast(usize::MAX)] {
        assert!(region_coverage(&[(&region).into()], rule).unwrap().is_empty());
    }
    same(&region_coverage(&[none[0], (&region).into(), none[1]], Exactly(1)).unwrap(), &region);
    let stop = CancellationState::new();
    stop.request_cancel();
    let error = region_coverage_with_cancel(&none, Odd, stop.token()).err().unwrap();
    assert_eq!((error.code, error.stage), (ErrorCode::Cancelled, Some(ErrorStage::InputValidation)));
}
