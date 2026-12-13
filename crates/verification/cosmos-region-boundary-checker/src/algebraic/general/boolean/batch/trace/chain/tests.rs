use super::*;
use crate::{DirectedFragment, PublishedRegion, publish_integer_contours};
use cosmos_foundation::{CancellationState, ErrorCode};
use cosmos_runtime::LedgerState;
use core::mem::size_of_val;
use Operation::*;

const EMPTY: CancellationToken<'static> = CancellationToken::empty();

fn rect(x: i32, u: i32) -> Result<PublishedRegion> {
    let p = [[x, 0], [u, 0], [u, 5], [x, 5]];
    let edges = core::array::from_fn::<_, 4, _>(|i| DirectedFragment::Segment {
        start: p[i], end: p[(i + 1) % 4],
    });
    publish_integer_contours(&[&edges], None, EMPTY, 0)
}

#[test]
fn return_area_and_tags_with_or_without_knots_or_refund_all() -> Result<()> {
    let (a, b) = (rect(0, 8)?, rect(4, 12)?);
    for (op, knots) in [(Union, true), (Intersection, false)] {
        let items = [(Union, Input::Legacy(&a)), (op, Input::Legacy(&b)), (op, Input::Legacy(&b))];
        let state = CancellationState::new();
        let cancel = state.token();
        let bytes = size_of_val(&items) as u64;
        let account = |limit| ordered_chain::admit(items.iter().copied(), cancel, bytes, control(0)?, limit);
        let full = account(WORKING_SET_LIMIT)?;
        let trace = execute(items.iter().copied(), cancel, &full, || {})?;
        assert_eq!(trace.region().piece_count(), 4);
        assert!(trace.0.index.is_some());
        assert_eq!(trace.0.knots.len() != 0, knots);
        assert_eq!(full.snapshot().state, LedgerState::ClosedWithResult);
        assert_eq!(full.snapshot().borrowed, a.borrowed_bytes()? + b.borrowed_bytes()? + bytes
            + cancel.borrowed_state_bytes() as u64);
        let peak = full.snapshot().high_water;
        drop(trace);
        let low = account(peak - 1)?;
        let err = execute(items.iter().copied(), cancel, &low, || panic!("不可交付")).err().unwrap();
        assert_eq!(err.code, ErrorCode::BudgetExceeded);
        let stop = account(peak)?;
        let err = execute(items.iter().copied(), cancel, &stop, || state.request_cancel()).err().unwrap();
        assert_eq!((err.code, err.stage), (ErrorCode::Cancelled, Some(ErrorStage::Commit)));
        for s in [low.snapshot(), stop.snapshot()] {
            assert_eq!((s.state, s.used, s.pending), (LedgerState::Sealed, s.exit, 0));
        }
        std::println!("有序链追溯 {op:?} 峰值 {peak} 字节");
    }
    Ok(())
}

#[test]
fn same_depth_wall_must_match_both_assignments_and_the_actual_orientation() -> Result<()> {
    let (left, right) = (rect(0, 5)?, rect(5, 10)?);
    let items = [(Union, Input::Legacy(&left)), (Difference, Input::Legacy(&right))];
    let ledger = ordered_chain::admit(items.iter().copied(), EMPTY, size_of_val(&items) as u64,
        control(0)?, WORKING_SET_LIMIT)?;
    let exercised = ordered_chain::with_chain(items.into_iter(), EMPTY, &ledger, true,
        |g, f, a, cover, extra| {
            let ((groups, roles), ops, writes) = extra.unwrap();
            let program = Program { ops: ops.as_slice(), writes: &writes };
            let mapping = Mapping::build(g, f, groups.as_slice(), roles.as_slice(), &ledger)?;
            mapping.verify(g, f, a, groups.as_slice(), roles.as_slice())?;
            let context = Context { groups: groups.as_slice(), mapping: &mapping, f, a, cover, program: Some(program) };
            with_area(g, f, a, cover, &ledger, |_, b, runs, _area| {
                let (mut words, selected) = context.draft(b, runs, &ledger, EMPTY)?;
                let check = |data: &[u32]| context.verify(b, runs, data, selected.as_slice(), &ledger, EMPTY);
                check(words.as_slice())?;
                let table = common::Table::read(words.as_slice()).unwrap();
                let row = (0..table.ends.len()).find(|&r| {
                    let data = table.sources(r).unwrap();
                    data[0] == data[1]
                }).unwrap();
                let start = words.len() - table.labels.len() + table.offsets[row] as usize;
                let slice = table.sources(row).unwrap();
                assert_eq!(slice.len(), 12);
                assert_eq!(&slice[0..3], &[1, 1, 1]);
                assert_eq!(slice[4], 2);
                for (i, value) in [(2, 2), (3, 3), (4, 0), (5, 1), (7, u32::MAX), (8, 6), (11, 3)] {
                    let before = core::mem::replace(&mut words.as_mut_slice()[start + i], value);
                    assert_ne!(before, value);
                    assert_eq!(check(words.as_slice()).unwrap_err().code, ErrorCode::CandidateRejected);
                    words.as_mut_slice()[start + i] = before;
                }
                // 同时反向仍保持两侧深度差为零，须由实际输入经过独立拒绝。
                for i in [8, 11] { words.as_mut_slice()[start + i] ^= 1; }
                assert_eq!(check(words.as_slice()).unwrap_err().code, ErrorCode::CandidateRejected);
                for i in [8, 11] { words.as_mut_slice()[start + i] ^= 1; }
                check(words.as_slice())
            })
        })?;
    assert!(exercised.is_some());
    ledger.seal()
}
