#![forbid(unsafe_code)]
use cosmos_api::{
    AlgebraicRegion, CancellationState, ClearanceSupport, ErrorCode, ErrorStage, Point, RawPoint32, Region,
    RegionBooleanOperation, RegionComponentLocation as Hit, RegionSeedSelection as Seeds, RegionSelection as Pick,
    RoundSupport, boolean_round_supports, difference, region_connectivity, relate_regions, select_region_at_points as select,
    select_region_at_points_with_cancel, union_round_supports, unite,
};

fn p(x: i32) -> Point { Point::try_from_i32(RawPoint32::new(x, x)).unwrap() }
fn square(a: i32, b: i32) -> Region { Region::rectangle([a,a], [b,b]).unwrap() }

#[test]
fn a_touching_pair_can_be_selected_separately_or_as_one_closed_component() {
    let a = square(0,6);
    let b = square(6,12);
    let two = unite(&a,&b).unwrap();
    let board = unite(&two,&square(16,20)).unwrap();
    let first = select(&board, Seeds::Interiors(&[p(1),p(2),p(1)])).unwrap();
    let both = select(&board, Seeds::Closed(&[p(6)])).unwrap();
    let from_inside = select(&board, Seeds::Closed(&[p(11)])).unwrap();
    let second = select(&board, Seeds::Interiors(&[p(11)])).unwrap();
    drop(board);
    for (actual, expected) in [(&first,&a),(&both,&two),(&from_inside,&two),(&second,&b)] {
        assert!(relate_regions(actual,expected).unwrap().same_set());
    }
}

#[test]
fn extracting_a_hole_around_an_island_and_filling_it_are_distinct() {
    let shell = difference(&square(0,40), &square(2,38)).unwrap();
    let ring = difference(&square(8,32), &square(12,28)).unwrap();
    let material = unite(&shell,&ring).unwrap();
    let points = [p(4),p(5),p(4)];
    let hole = select(&material, Seeds::Holes(&points)).unwrap();
    let only_outer = select(&material, Seeds::FillHoles(&points)).unwrap();
    let expected = difference(&square(2,38), &square(8,32)).unwrap();
    assert!(relate_regions(&hole,&expected).unwrap().same_set());
    let expected = difference(&square(0,40), &square(12,28)).unwrap();
    assert!(relate_regions(&only_outer,&expected).unwrap().same_set());
    let remaining = select(&only_outer, Seeds::Holes(&[p(18)])).unwrap();
    assert!(relate_regions(&remaining,&square(12,28)).unwrap().same_set());
    let solid = select(&material, Seeds::FillAllHoles).unwrap();
    assert!(relate_regions(&solid,&square(0,40)).unwrap().same_set());
}

#[test]
fn tangent_drill_holes_agree_with_the_bound_local_selection_and_the_original_disks() {
    let center = |x| Point::try_from_i32(RawPoint32::new(x,0)).unwrap();
    let disk = |x,d| RoundSupport { support: ClearanceSupport::Point(center(x)), diameter_nm: d };
    let pads = [disk(0,31)];
    let drills = [disk(-3,6), disk(3,6)];
    let board = boolean_round_supports(&pads,&drills,RegionBooleanOperation::Difference).unwrap();
    let index = region_connectivity(&board).unwrap();
    let points = [center(-3),center(3)];
    let locations = index.locate_batch(&points).unwrap();
    for (i,point) in points.iter().enumerate() {
        let Some(Hit::Complement { complement: id }) = locations.get(i) else { panic!() };
        let p = [*point];
        let actual = select(&board, Seeds::Holes(&p)).unwrap();
        let expected = union_round_supports(&[drills[i]]).unwrap();
        assert!(relate_regions(&actual, &expected).unwrap().same_set());
        let filled = select(&board, Seeds::FillHoles(&p)).unwrap();
        let by_id = index.select(Pick::FillHoles(&[id])).unwrap();
        assert!(relate_regions(&filled,&by_id).unwrap().same_set());
        let other = union_round_supports(&[drills[1-i]]).unwrap();
        let original = union_round_supports(&pads).unwrap();
        let expected = AlgebraicRegion::difference((&original, &other)).unwrap();
        assert!(relate_regions(&filled, &expected).unwrap().same_set());
    }
}

#[test]
fn empty_requests_outside_and_a_late_ambiguous_seed_do_not_select_other_faces() {
    let board = difference(&square(0,20), &square(4,16)).unwrap();
    let empty = union_round_supports(&[]).unwrap();
    for pick in [Seeds::Interiors(&[]), Seeds::Closed(&[]), Seeds::Holes(&[])] {
        assert!(select(&board,pick).unwrap().is_empty());
        assert!(select(&empty,pick).unwrap().is_empty());
    }
    assert!(relate_regions(&select(&board,Seeds::FillHoles(&[])).unwrap(), &board).unwrap().same_set());
    assert!(select(&empty, Seeds::FillAllHoles).unwrap().is_empty());
    assert_eq!(select(&empty, Seeds::Closed(&[p(1)])).err().unwrap().input_index, Some(0));
    for (pick,pos) in [
        (Seeds::Interiors(&[p(2),p(3),p(4),p(7)]),2),
        (Seeds::Closed(&[p(4),p(7)]),1),
        (Seeds::Holes(&[p(10),p(30)]),1),
        (Seeds::FillHoles(&[p(8),p(8),p(4)]),2),
    ] {
        let err = select(&board,pick).err().unwrap();
        assert_eq!((err.code,err.stage,err.input_index),
            (ErrorCode::ContractMismatch,Some(ErrorStage::InputValidation),Some(pos)));
    }
    let state = CancellationState::new();
    state.request_cancel();
    let err = select_region_at_points_with_cancel(&board, Seeds::Holes(&[p(30)]), state.token()).err().unwrap();
    assert_eq!(err.code,ErrorCode::Cancelled);
}
