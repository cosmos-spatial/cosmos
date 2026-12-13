use cosmos_api::{
    AlgebraicRegion, Region, RegionSelection as Pick, difference, region_connectivity, relate_regions,
    unite,
};

fn square(a: i32,b: i32) -> Region {
    Region::rectangle([a,a],[b,b]).unwrap()
}

#[test]
fn a_hole_around_an_island_is_an_annulus_and_filling_it_removes_both_walls() {
    let outer = square(0,40);
    let void = square(5,35);
    let island = square(12,28);
    let original = unite(&difference(&outer,&void).unwrap(),&island).unwrap();
    let index = region_connectivity(&original).unwrap();
    assert_eq!((index.closed_count(),index.hole_count()),(2,1));
    let hole = index.select(Pick::Holes(&[1])).expect("取出孔时排除岛的内部");
    let filled = index.select(Pick::FillHoles(&[1])).unwrap();
    drop(index);
    drop(original);
    assert!(relate_regions(&hole,&difference(&void,&island).unwrap()).unwrap().same_set());
    assert!(relate_regions(&filled,&outer).unwrap().same_set());
    assert_eq!((hole.boundary_walk_count(),filled.boundary_walk_count()),(2,1));
    let again = AlgebraicRegion::difference((&filled,&hole)).unwrap();
    assert!(relate_regions(&again,&unite(&difference(&outer,&void).unwrap(),&island).unwrap()).unwrap().same_set());
}

use cosmos_api::{
    CancellationState, ClearanceSupport, ErrorCode, ErrorStage, Point, RawPoint32,
    RegionBooleanOperation as Op, RoundSupport, boolean_round_supports, union_round_supports,
};

fn pad(x: i32,d: u32) -> RoundSupport {
    let p = Point::try_from_i32(RawPoint32::new(x,0)).unwrap();
    RoundSupport { support:ClearanceSupport::Point(p),diameter_nm:d }
}

#[test]
fn selecting_a_tangent_disk_erases_the_old_contact_cut() {
    let center = Point::try_from_i32(RawPoint32::new(6,8)).unwrap();
    let supports = [pad(0,10),RoundSupport { support:ClearanceSupport::Point(center),diameter_nm:10 }];
    let r = union_round_supports(&supports).unwrap();
    let c = region_connectivity(&r).unwrap();
    assert!(c.piece_count()>4);
    let a = c.select(Pick::Interiors(&[0])).unwrap();
    let b = c.select(Pick::Interiors(&[1])).unwrap();
    assert_eq!((a.boundary_piece_count(),b.boundary_piece_count()),(2,2));
    let common = AlgebraicRegion::intersect_ordinary((&a,&b)).unwrap();
    assert_eq!(common.isolated_points().len(),1);
    assert!(relate_regions(&AlgebraicRegion::unite((&a,&b)).unwrap(),&r).unwrap().same_set());
    for pick in [Pick::Closed(&[0]),Pick::Interiors(&[1,0,0,1]),Pick::FillAllHoles] {
        assert!(relate_regions(&c.select(pick).unwrap(),&r).unwrap().same_set());
    }
}

#[test]
fn filling_one_of_two_kissing_holes_keeps_only_the_other_circle() {
    let blanks = [pad(-3,6),pad(3,6)];
    let outside = [pad(0,30)];
    let r = boolean_round_supports(&outside,&blanks,Op::Difference).unwrap();
    let index = region_connectivity(&r).unwrap();
    assert_eq!(index.hole_count(),2);
    let both = index.select(Pick::Holes(&[2,1,2])).unwrap();
    assert!(relate_regions(&both,&union_round_supports(&blanks).unwrap()).unwrap().same_set());
    for id in [1,2] {
        let kept = index.select(Pick::Holes(&[3-id])).unwrap();
        let one = index.select(Pick::FillHoles(&[id,id])).unwrap();
        assert_eq!(one.boundary_walk_count(),2);
        assert_eq!(region_connectivity(&one).unwrap().hole_count(),1);
        let expected = AlgebraicRegion::difference((&union_round_supports(&outside).unwrap(),&kept)).unwrap();
        assert!(relate_regions(&one,&expected).unwrap().same_set());
    }
    for p in [Pick::FillHoles(&[1,2]), Pick::FillAllHoles] {
        let full = index.select(p).unwrap();
        assert!(relate_regions(&full,&union_round_supports(&outside).unwrap()).unwrap().same_set());
    }
}

#[test]
fn nesting_changes_when_filling_only_the_annulus_or_only_the_center() {
    let shell = difference(&square(0,40),&square(2,38)).unwrap();
    let ring = difference(&square(8,32),&square(12,28)).unwrap();
    let original = unite(&shell,&ring).unwrap();
    let c = region_connectivity(&original).unwrap();
    let filled_inner = unite(&shell,&square(8,32)).unwrap();
    let filled_outer = difference(&square(0,40),&square(12,28)).unwrap();
    let mut found = [false;2];
    for id in 1..=2 {
        let result = c.select(Pick::FillHoles(&[id])).unwrap();
        if relate_regions(&result,&filled_inner).unwrap().same_set() { found[0] = true; }
        if relate_regions(&result,&filled_outer).unwrap().same_set() { found[1] = true; }
    }
    assert_eq!(found,[true;2]);
    let mut parts = [false;2];
    for id in [0,1] {
        let r = c.select(Pick::Closed(&[id])).unwrap();
        if relate_regions(&r,&shell).unwrap().same_set() { parts[0] = true; }
        if relate_regions(&r,&ring).unwrap().same_set() { parts[1] = true; }
    }
    assert_eq!(parts,[true;2]);
    let full = c.select(Pick::FillAllHoles).unwrap();
    assert!(relate_regions(&full,&square(0,40)).unwrap().same_set());
}

#[test]
fn compact_and_empty_and_empty_requests_are_distinct() {
    let vertices = [[0,0],[10,0],[9,8],[0,11]].map(|[x,y]| Point::try_from_i32(RawPoint32::new(x,y)).unwrap());
    let r = AlgebraicRegion::offset_convex_polygon(&vertices,3).unwrap();
    let c = region_connectivity(&r).unwrap();
    let empty = union_round_supports(&[]).unwrap();
    let none = region_connectivity(&empty).unwrap();
    let bad = none.select(Pick::Holes(&[1])).err().unwrap();
    assert_eq!((bad.code,bad.input_index),(ErrorCode::ResultIndexOutOfRange,Some(0)));
    for pick in [Pick::Interiors(&[]),Pick::Closed(&[]),Pick::Holes(&[])] {
        assert!(c.select(pick).unwrap().is_empty());
        assert!(none.select(pick).unwrap().is_empty());
    }
    for pick in [Pick::FillHoles(&[]),Pick::FillAllHoles] {
        assert!(relate_regions(&c.select(pick).unwrap(),&r).unwrap().same_set());
        assert!(none.select(pick).unwrap().is_empty());
    }
}

#[test]
fn bad_component_numbers_use_the_original_position_and_abort_before_output() {
    let r = difference(&square(0,10),&square(2,8)).unwrap();
    let c = region_connectivity(&r).unwrap();
    let range = ErrorCode::ResultIndexOutOfRange;
    for (pick,code,pos) in [
        (Pick::Interiors(&[0,0,usize::MAX]),range,2),
        (Pick::Closed(&[1]),range,0),
        (Pick::Holes(&[1,0,2]),ErrorCode::ContractMismatch,1),
        (Pick::FillHoles(&[1,2,0]),range,1),
    ] {
        let e = c.select(pick).err().unwrap();
        assert_eq!((e.code,e.input_index,e.stage),(code,Some(pos),Some(ErrorStage::InputValidation)));
    }
    let state = CancellationState::new();
    state.request_cancel();
    let e = c.select_with_cancel(Pick::Holes(&[0]),state.token()).err().unwrap();
    assert_eq!((e.code,e.stage),(ErrorCode::Cancelled,Some(ErrorStage::InputValidation)));
}
