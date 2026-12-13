use cosmos_api::{
    AlgebraicRegion, Region, RegionCoverage::*, RegionCoverageTrace, relate_regions, trace_region_coverage,
};

fn rect(x: i32, u: i32) -> Region { Region::rectangle([x, 0], [u, 6]).unwrap() }

fn visit(trace: &RegionCoverageTrace, mut inspect: impl FnMut(cosmos_api::RegionCoverageSpan<'_>)) {
    assert!(trace.span_count(trace.boundary_piece_count()).is_none());
    assert!(trace.span(usize::MAX, 0).is_none());
    for piece in 0..trace.boundary_piece_count() {
        assert!(trace.boundary_piece_view(piece).is_some());
        assert!(trace.boundary_piece_topology(piece).is_some());
        let n = trace.span_count(piece).unwrap();
        assert!(n != 0 && trace.span(piece, n).is_none());
        for i in 0..n {
            let span = trace.span(piece, i).unwrap();
            assert!(span.source_count() > 0 && span.source(span.source_count()).is_none());
            assert!(span.source(usize::MAX).is_none());
            inspect(span);
        }
    }
}

#[test]
fn a_repeated_input_and_its_opposite_neighbor_all_explain_the_wall() {
    let a = rect(0, 5);
    let b = AlgebraicRegion::offset_region(&rect(5, 9), 0).unwrap();
    let trace = trace_region_coverage(&[(&a).into(), (&b).into(), (&a).into()], Exactly(2))
        .expect("反向邻接边也必须列入来源");
    assert_eq!((trace.boundary_walk_count(), trace.boundary_piece_count()), (1, 4));
    let mut shared = 0;
    visit(&trace, |span| {
        assert_eq!(span.left_depth, 2);
        let ids: Vec<_> = (0..span.source_count()).map(|i| span.source(i).unwrap()).collect();
        let first = ids[0];
        let last = *ids.last().unwrap();
        assert_eq!((first.input, last.input), (0, 2));
        assert!(!first.reversed && !last.reversed && first.edge == last.edge);
        assert!(a.edge(first.edge as usize).is_some());
        match span.right_depth {
            0 => assert_eq!(ids.len(), 2),
            1 => {
                shared += 1;
                assert_eq!(ids.len(), 3);
                assert!(ids[1].input == 1 && ids[1].reversed);
                assert!(b.boundary_piece_view(ids[1].edge as usize).is_some());
            }
            _ => panic!("外侧层数错误"),
        }
    });
    assert_eq!(shared, 1);
    assert!(relate_regions(&trace.into_region(), &a).unwrap().same_set());
}

use cosmos_api::{
    AlgebraicBoundaryPieceView as View, CancellationState, ClearanceSupport, ErrorCode, ErrorStage,
    Point, RawPoint32, RoundSupport, region_coverage, trace_region_coverage_with_cancel, union_round_supports,
};

#[path = "general_erosion/values.rs"]
mod values;

#[test]
fn same_straight_edge_changes_sources_at_an_internal_cut() {
    let a = rect(0, 4);
    let b = AlgebraicRegion::offset_region(&rect(4, 12), 0).unwrap();
    let trace = trace_region_coverage(&[(&b).into(), (&a).into()], AtLeast(1)).unwrap();
    drop((a, b));
    assert_eq!(trace.boundary_piece_count(), 4);
    let mut multi = 0;
    for i in 0..4 {
        if trace.span_count(i).unwrap() == 1 { continue; }
        multi += 1;
        assert_eq!(trace.span_count(i), Some(2));
        let first = trace.span(i, 0).unwrap();
        let second = trace.span(i, 1).unwrap();
        assert_eq!((first.source_count(), second.source_count()), (1, 1));
        let (a, b) = (first.source(0).unwrap(), second.source(0).unwrap());
        assert!(!a.reversed && !b.reversed && a.input != b.input);
        let (View::Segment(p), View::Segment(q)) = (first.geometry, second.geometry) else { panic!() };
        values::integer(p.endpoints[1][0], 4);
        values::integer(q.endpoints[0][0], 4);
        let (x, u, y) = if a.input == 1 { (0, 12, 0) } else { (12, 0, 6) };
        values::integer(p.endpoints[0][0], x);
        values::integer(q.endpoints[1][0], u);
        values::integer(p.endpoints[1][1], y);
        values::integer(q.endpoints[0][1], y);
    }
    assert_eq!(multi, 2);
    assert!(relate_regions(&trace.into_region(), &rect(0, 12)).unwrap().same_set());
}

fn disk(x: i32, diameter_nm: u32) -> AlgebraicRegion {
    let point = Point::try_from_i32(RawPoint32::new(x, 0)).unwrap();
    union_round_supports(&[RoundSupport { support: ClearanceSupport::Point(point), diameter_nm }]).unwrap()
}

#[test]
fn a_hole_can_be_on_the_deeper_side_of_the_result() {
    let a = Region::rectangle([-10, -10], [10, 10]).unwrap();
    let b = disk(0, 7);
    let other = Region::rectangle([-10, -10], [10, 10]).unwrap();
    let inputs = [(&a).into(), (&b).into(), (&other).into()];
    let expected = AlgebraicRegion::difference((&a, &b)).unwrap();
    let trace = trace_region_coverage(&inputs, Exactly(2)).unwrap();
    assert_eq!(trace.boundary_walk_count(), 2);
    let mut hole = 0;
    visit(&trace, |span| {
        assert_eq!(span.left_depth, 2);
        if matches!(span.geometry, View::Arc(_)) {
            hole += 1;
            assert_eq!((span.right_depth, span.source_count()), (3, 1));
            let s = span.source(0).unwrap();
            assert_eq!(s.input, 1);
            assert!(s.reversed && b.boundary_piece_view(s.edge as usize).is_some());
        } else {
            assert_eq!((span.right_depth, span.source_count()), (0, 2));
            assert_eq!((span.source(0).unwrap().input, span.source(1).unwrap().input), (0, 2));
        }
    });
    assert!(hole >= 2);
    drop((a, b, other));
    let result = trace.into_region();
    assert!(AlgebraicRegion::symmetric_difference((&result, &expected)).unwrap().is_empty());
}

#[test]
fn odd_crossing_disks_switch_side_and_tangent_points_do_not_join_sources() {
    let a = disk(0, 10);
    for x in [6, 10] {
        let b = disk(x, 10);
        let inputs = [(&a).into(), (&b).into()];
        let expected = region_coverage(&inputs, Odd).unwrap();
        let trace = trace_region_coverage(&inputs, Odd).unwrap();
        let mut reversed = [false; 2];
        let mut direct = [false; 2];
        visit(&trace, |span| {
            assert_eq!((span.left_depth, span.source_count()), (1, 1));
            let source = span.source(0).unwrap();
            if source.reversed {
                assert_eq!(span.right_depth, 2);
                reversed[source.input as usize] = true;
            } else {
                assert_eq!(span.right_depth, 0);
                direct[source.input as usize] = true;
            }
        });
        assert_eq!(direct, [true; 2]);
        assert_eq!(reversed, [x < 10; 2]);
        assert!(relate_regions(&trace.into_region(), &expected).unwrap().same_set());
    }
}

#[test]
fn empty_area_has_no_lineage_and_errors_keep_their_stage() {
    let a = rect(0, 8);
    let inputs = [(&a).into(), (&a).into()];
    let trace = trace_region_coverage(&inputs, Odd).unwrap();
    assert!(trace.is_empty() && trace.span_count(0).is_none() && trace.span(0, 0).is_none());
    assert!(trace.into_region().is_empty());
    assert!(trace_region_coverage(&[], AtLeast(1)).unwrap().is_empty());
    assert_eq!(trace_region_coverage(&[], Exactly(0)).err().unwrap().code, ErrorCode::ContractMismatch);
    let stop = CancellationState::new();
    stop.request_cancel();
    let err = trace_region_coverage_with_cancel(&inputs, AtLeast(1), stop.token()).err().unwrap();
    assert_eq!((err.code, err.stage), (ErrorCode::Cancelled, Some(ErrorStage::InputValidation)));
}

#[test]
fn interleaved_aliases_keep_their_original_positions_even_on_a_coincident_arc() {
    let a = disk(0, 13);
    let b = disk(0, 13);
    let far = rect(30, 40);
    let inputs: Vec<cosmos_api::RegionRef<'_>> = (0..153).map(|i| match i % 3 {
        0 => (&a).into(),
        1 => (&far).into(),
        _ => (&b).into(),
    }).collect();
    let trace = trace_region_coverage(&inputs, AtLeast(100)).unwrap();
    assert!(!trace.is_empty());
    visit(&trace, |span| {
        assert_eq!((span.left_depth, span.right_depth, span.source_count()), (102, 0, 102));
        for i in 0..102 {
            let s = span.source(i).unwrap();
            assert_eq!(s.input as usize, 3 * (i / 2) + 2 * (i % 2));
            assert!(!s.reversed && a.boundary_piece_view(s.edge as usize).is_some());
        }
    });
    assert!(relate_regions(&trace.into_region(), &a).unwrap().same_set());
}

#[test]
fn a_crossing_changes_both_depths_on_one_straight_edge_without_becoming_its_source() {
    let trace = {
        let p = |x, y| Point::try_from_i32(RawPoint32::new(x, y)).unwrap();
        let circle = union_round_supports(&[RoundSupport {
            support: ClearanceSupport::Circle { center: p(0, 0), through: p(2, 2) }, diameter_nm: 8,
        }]).unwrap();
        let mask = Region::rectangle([-9, 1], [9, 9]).unwrap();
        trace_region_coverage(&[(&mask).into(), (&circle).into(), (&mask).into()], AtLeast(2)).unwrap()
    };
    assert_eq!(trace.boundary_piece_count(), 4);
    let bottom = (0..4).find(|&i| trace.span_count(i) == Some(3)).unwrap();
    for j in 0..3 {
        let span = trace.span(bottom, j).unwrap();
        let extra = u32::from(j == 1);
        assert_eq!((span.left_depth, span.right_depth), (2 + extra, extra));
        assert_eq!(span.source_count(), 2);
        assert_eq!((span.source(0).unwrap().input, span.source(1).unwrap().input), (0, 2));
        let View::Segment(s) = span.geometry else { panic!() };
        for (i, [x, y]) in s.endpoints.into_iter().enumerate() {
            values::integer(y, 1);
            match j + i {
                0 => values::integer(x, -9),
                1 => values::quartic(x, false),
                2 => values::quartic(x, true),
                _ => values::integer(x, 9),
            }
        }
    }
}
