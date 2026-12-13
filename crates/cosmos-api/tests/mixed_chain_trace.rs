#![forbid(unsafe_code)]

use cosmos_api::{
    AlgebraicRegion, MixedRegionInstruction as Step, Region, RegionBooleanOperation::{Difference, Union},
    trace_mixed_region_chain,
};

fn strip(x: i32, u: i32) -> Region { Region::rectangle([x, 0], [u, 6]).unwrap() }

#[test]
fn coincident_opposite_walls_at_the_same_depth_have_distinct_last_writes() {
    let a = strip(-5, 0);
    let b = AlgebraicRegion::offset_region(&strip(0, 5), 0).unwrap();
    let trace = trace_mixed_region_chain(&a, &[Step { operation: Difference, operand: (&b).into() }])
        .expect("同深度的反向共边也必须有来源");
    drop((a, b));
    let mut common = 0;
    for piece in 0..trace.boundary_piece_count() {
        for i in 0..trace.span_count(piece).unwrap() {
            let s = trace.span(piece, i).unwrap();
            if s.source_count() == 2 {
                common += 1;
                let (first, second) = (s.source(0).unwrap(), s.source(1).unwrap());
                assert_eq!((first.input, first.operation, first.reversed), (0, Union, false));
                assert_eq!((second.input, second.operation, second.reversed), (1, Difference, true));
                let (l, r) = (s.left.last_write.unwrap(), s.right.last_write.unwrap());
                assert_eq!((s.left.depth, s.right.depth), (1, 1));
                assert_eq!((l.input, l.operation), (0, Union));
                assert_eq!((r.input, r.operation), (1, Difference));
                assert!(!s.left.inverted && !s.right.inverted);
            }
        }
    }
    assert_eq!(common, 1);
}

use cosmos_api::{
    CancellationState, ClearanceSupport, ErrorCode, ErrorStage, MixedRegionChainTrace, Point, RawPoint32,
    RegionBooleanOperation::{Intersection, SymmetricDifference}, RegionChainSide, RegionChainWrite,
    RoundSupport, evaluate_mixed_region_chain, relate_regions, trace_mixed_region_chain_with_cancel,
    union_round_supports, unite_regions,
};

fn material(side: RegionChainSide) -> bool {
    side.last_write.is_some_and(|w| w.operation == Union) ^ side.inverted
}

fn inspect(trace: &MixedRegionChainTrace, mut check: impl FnMut(cosmos_api::RegionChainSpan<'_>)) {
    assert!(!trace.is_empty());
    assert!(trace.boundary_walk_count() > 0);
    assert!(trace.boundary_piece_view(usize::MAX).is_none());
    assert!(trace.span_count(usize::MAX).is_none());
    assert!(trace.span(usize::MAX, usize::MAX).is_none());
    for piece in 0..trace.boundary_piece_count() {
        let count = trace.span_count(piece).unwrap();
        assert!(count > 0 && trace.span(piece, count).is_none());
        assert!(trace.boundary_piece_view(piece).is_some());
        let (walk, next) = trace.boundary_piece_topology(piece).unwrap();
        assert!(walk < trace.boundary_walk_count() && next < trace.boundary_piece_count());
        for index in 0..count {
            let s = trace.span(piece, index).unwrap();
            assert!(material(s.left) && !material(s.right));
            assert!(s.source_count() > 0 && s.source(usize::MAX).is_none());
            assert!(s.source(s.source_count()).is_none());
            let mut jump = 0i64;
            let mut last = None;
            for i in 0..s.source_count() {
                let source = s.source(i).unwrap();
                assert!(last.is_none_or(|x| x < source.input));
                last = Some(source.input);
                jump += if source.reversed { -1 } else { 1 };
            }
            assert_eq!(jump, i64::from(s.left.depth) - i64::from(s.right.depth));
            check(s);
        }
    }
}

#[test]
fn a_remote_intersection_can_clear_both_faces_without_sharing_an_edge() {
    let seed = Region::rectangle([-20, -20], [20, 20]).unwrap();
    let remote = strip(30, 40);
    let mask = strip(0, 6);
    let steps = [
        Step { operation: Intersection, operand: (&remote).into() },
        Step { operation: SymmetricDifference, operand: (&mask).into() },
    ];
    let trace = trace_mixed_region_chain(&seed, &steps).unwrap();
    inspect(&trace, |s| {
        assert_eq!(s.source_count(), 1);
        let x = s.source(0).unwrap();
        assert_eq!((x.operation, x.input, x.reversed), (SymmetricDifference, 2, false));
        assert_eq!((s.left.depth, s.right.depth), (2, 1));
        for side in [s.left, s.right] {
            assert_eq!(side.last_write, Some(RegionChainWrite { operation: Intersection, input: 1 }));
        }
        assert!(s.left.inverted && !s.right.inverted);
    });
    assert!(relate_regions(&trace.into_region(), &mask).unwrap().same_set());
}

#[test]
fn same_direction_aliases_keep_the_last_forcing_position_and_parity() {
    let mask = strip(0, 8);
    let clear = Step { operation: Difference, operand: (&mask).into() };
    let flip = Step { operation: SymmetricDifference, operand: (&mask).into() };
    let trace = trace_mixed_region_chain(&mask, &[flip, clear, flip]).unwrap();
    inspect(&trace, |s| {
        assert_eq!(s.source_count(), 4);
        assert_eq!(s.left.last_write, Some(RegionChainWrite { input: 2, operation: Difference }));
        assert!(s.left.inverted);
        assert_eq!(s.right, RegionChainSide { depth: 0, last_write: None, inverted: false });
        for (i, op) in [Union, SymmetricDifference, Difference, SymmetricDifference].into_iter().enumerate() {
            let value = s.source(i).unwrap();
            assert_eq!((value.operation, value.input, value.reversed), (op, i as u32, false));
            assert_eq!(value.edge, s.source(0).unwrap().edge);
        }
    });
    let removed = trace_mixed_region_chain(&mask, &[clear]).unwrap();
    assert!(removed.is_empty());
    assert!(removed.span_count(0).is_none() && removed.into_region().is_empty());
}

#[test]
fn arc_flip_has_no_force_and_the_returned_material_survives() {
    let empty = unite_regions(&[]).unwrap();
    let center = Point::try_from_i32(RawPoint32::new(0, 0)).unwrap();
    let circle = union_round_supports(&[RoundSupport {
        support: ClearanceSupport::Point(center), diameter_nm: 7,
    }]).unwrap();
    let step = Step { operation: SymmetricDifference, operand: (&circle).into() };
    let direct = evaluate_mixed_region_chain(&empty, &[step]).unwrap();
    let trace = trace_mixed_region_chain(&empty, &[step]).unwrap();
    drop((circle, empty));
    inspect(&trace, |s| {
        assert!(matches!(s.geometry, cosmos_api::AlgebraicBoundaryPieceView::Arc(_)));
        assert_eq!(s.left, RegionChainSide { depth: 1, last_write: None, inverted: true });
        assert_eq!(s.right, RegionChainSide { depth: 0, last_write: None, inverted: false });
        assert_eq!(s.source_count(), 1);
        assert_eq!(s.source(0).unwrap().input, 1);
    });
    let area = trace.into_region();
    assert!(!area.is_empty());
    assert!(AlgebraicRegion::symmetric_difference((&area, &direct)).unwrap().is_empty());
}

#[test]
fn two_overlapping_plates_change_source_and_write_along_one_edge() {
    let a = strip(0, 8);
    let b = AlgebraicRegion::offset_region(&strip(4, 12), 0).unwrap();
    let ins = Step { operation: Union, operand: (&b).into() };
    let trace = trace_mixed_region_chain(&a, &[ins]).unwrap();
    drop((a, b));
    let mut shared = 0;
    let mut split = 0;
    inspect(&trace, |s| {
        assert_eq!(s.right, RegionChainSide { depth: 0, last_write: None, inverted: false });
        assert_eq!(s.left.depth as usize, s.source_count());
        let last = s.source(s.source_count() - 1).unwrap().input;
        assert_eq!(s.left.last_write, Some(RegionChainWrite { input: last, operation: Union }));
        if s.source_count() == 2 {
            shared += 1;
            assert_eq!((s.source(0).unwrap().input, last), (0, 1));
        }
    });
    for p in 0..trace.boundary_piece_count() {
        if trace.span_count(p) == Some(3) {
            split += 1;
            let counts = [0, 1, 2].map(|i| trace.span(p, i).unwrap().source_count());
            assert_eq!(counts, [1, 2, 1]);
        }
    }
    assert_eq!((shared, split), (2, 2));
    assert!(relate_regions(&trace.into_region(), &strip(0, 12)).unwrap().same_set());
}

#[test]
fn cancelled_input_is_not_converted_and_an_empty_chain_keeps_the_seed() {
    let seed = strip(0, 7);
    let trace = trace_mixed_region_chain(&seed, &[]).unwrap();
    inspect(&trace, |s| {
        assert_eq!(s.left.last_write, Some(RegionChainWrite { input: 0, operation: Union }));
        assert_eq!(s.right.last_write, None);
    });
    struct Unread;
    impl From<Unread> for cosmos_api::RegionRef<'static> {
        fn from(_: Unread) -> Self { panic!("不可读取已取消的种子") }
    }
    let state = CancellationState::new();
    state.request_cancel();
    let e = trace_mixed_region_chain_with_cancel(Unread, &[], state.token()).err().unwrap();
    assert_eq!((e.code, e.stage), (ErrorCode::Cancelled, Some(ErrorStage::InputValidation)));
}

#[test]
fn whole_mask_inversion_swaps_directions_on_the_hole_wall() {
    let plate = Region::rectangle([-12, -12], [12, 12]).unwrap();
    let hole = strip(-4, 4);
    let result = trace_mixed_region_chain(&hole, &[Step {
        operation: SymmetricDifference, operand: (&plate).into(),
    }]).unwrap();
    let mut inside = 0;
    inspect(&result, |s| {
        let first = s.source(0).unwrap();
        if first.input == 0 {
            inside += 1;
            assert!(first.reversed && s.left.inverted && s.right.inverted);
            assert_eq!(s.left.last_write, None);
            assert_eq!(s.right.last_write, Some(RegionChainWrite { input: 0, operation: Union }));
        }
    });
    assert_eq!(inside, 4);
    let expected = cosmos_api::difference(&plate, &hole).unwrap();
    assert!(relate_regions(&result.into_region(), &expected).unwrap().same_set());
}
