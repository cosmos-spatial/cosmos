use super::*;
use crate::{DirectedFragment, PublishedRegion, publish_integer_contours};
use core::mem::size_of_val;
use cosmos_foundation::{CancellationState, ErrorCode};
use RegionCoverage::AtLeast;
use cosmos_runtime::LedgerState;

const EMPTY: CancellationToken<'static> = CancellationToken::empty();

fn rect(x: i32, u: i32) -> Result<PublishedRegion> {
    let p = [[x, 0], [u, 0], [u, 5], [x, 5]];
    let edges = core::array::from_fn::<_, 4, _>(|i| DirectedFragment::Segment {
        start: p[i], end: p[(i + 1) % 4],
    });
    publish_integer_contours(&[&edges], None, EMPTY, 0)
}

fn account(inputs: &[Input<'_>], token: CancellationToken<'_>, limit: u64) -> Result<ResourceLedger> {
    budget::budget(inputs.iter().copied(), token, size_of_val(inputs) as u64, control(0)?, limit)
}

#[test]
fn return_the_same_area_directory_and_only_needed_knots_or_nothing() -> Result<()> {
    let (a, b) = (rect(0, 8)?, rect(4, 12)?);
    let inputs = [Input::Legacy(&a), Input::Legacy(&b), Input::Legacy(&a)];
    for (rule, knots) in [(AtLeast(1), true), (AtLeast(3), false)] {
        let state = CancellationState::new();
        let cancel = state.token();
        let full = account(&inputs, cancel, WORKING_SET_LIMIT)?;
        let trace = execute(inputs.iter().copied(), rule, cancel, &full, || {})?;
        assert_eq!(trace.region().piece_count(), 4);
        assert!(trace.0.index.is_some());
        assert_eq!(trace.0.knots.len() != 0, knots);
        assert_eq!(full.snapshot().state, LedgerState::ClosedWithResult);
        assert_eq!(full.snapshot().borrowed, a.borrowed_bytes()? + b.borrowed_bytes()?
            + (size_of_val(&inputs) + cancel.borrowed_state_bytes()) as u64);
        let peak = full.snapshot().high_water;
        drop(trace);
        let low = account(&inputs, cancel, peak - 1)?;
        let err = execute(inputs.iter().copied(), rule, cancel, &low, || panic!("不可交付")).err().unwrap();
        assert_eq!(err.code, ErrorCode::BudgetExceeded);
        let stop = account(&inputs, cancel, peak)?;
        let err = execute(inputs.iter().copied(), rule, cancel, &stop, || state.request_cancel()).err().unwrap();
        assert_eq!((err.code, err.stage), (ErrorCode::Cancelled, Some(ErrorStage::Commit)));
        for snapshot in [low.snapshot(), stop.snapshot()] {
            assert_eq!((snapshot.state, snapshot.used, snapshot.pending), (LedgerState::Sealed, snapshot.exit, 0));
        }
        std::println!("覆盖追溯 {rule:?} 峰值 {peak} 字节");
    }
    Ok(())
}

#[test]
fn shifted_depths_wrong_positions_edges_and_directions_cannot_pass() -> Result<()> {
    use RegionCoverage::Exactly;
    let (a, b) = (rect(0, 8)?, rect(8, 16)?);
    let inputs = [Input::Legacy(&a), Input::Legacy(&b), Input::Legacy(&a)];
    let ledger = account(&inputs, EMPTY, WORKING_SET_LIMIT)?;
    let exercised = with_coverage(inputs.iter().copied(), Exactly(2), EMPTY, &ledger, true,
        |g, f, a, cover, directory| {
            let (groups, roles) = directory.unwrap();
            let groups = groups.as_slice();
            let roles = roles.as_slice();
            let mut mapping = Mapping::build(g, f, groups, roles, &ledger)?;
            mapping.verify(g, f, a, groups, roles)?;
            mapping.positions.as_mut_slice().swap(0, 2);
            let e = mapping.verify(g, f, a, groups, roles).unwrap_err();
            assert_eq!(e.code, ErrorCode::CandidateRejected);
            mapping.positions.as_mut_slice().swap(0, 2);
            mapping.forward.as_mut_slice()[0] ^= true;
            let e = mapping.verify(g, f, a, groups, roles).unwrap_err();
            assert_eq!(e.code, ErrorCode::CandidateRejected);
            mapping.forward.as_mut_slice()[0] ^= true;
            mapping.verify(g, f, a, groups, roles)?;
            let context = Context { groups, mapping: &mapping, f, a, cover, program: None };
            with_area(g, f, a, cover, &ledger, |_, b, runs, _area| {
                let (mut words, selected) = context.draft(b, runs, &ledger, EMPTY)?;
                let check = |data: &[u32]| context.verify(b, runs, data, selected.as_slice(), &ledger, EMPTY);
                check(words.as_slice())?;
                let table = common::Table::read(words.as_slice()).unwrap();
                let row = (0..table.ends.len()).find(|&r| table.sources(r).unwrap()[1] == 1).unwrap();
                let at = words.len() - table.labels.len() + table.offsets[row] as usize;
                let offsets = words.len() - table.labels.len() - table.offsets.len();
                let after = offsets + table.offsets.len();
                // 删掉一对相反来源或多报一对，偏移仍自洽，层差及有序性不变。
                let mut missing = words.as_slice().to_vec();
                missing.drain(at + 2..at + 8);
                for offset in &mut missing[offsets + row + 1..after] { *offset -= 6; }
                assert_eq!(check(&missing).unwrap_err().code, ErrorCode::CandidateRejected);
                let mut extra = words.as_slice().to_vec();
                extra.splice(at + 11..at + 11, [3, 0, 1, 4, 0, 0]);
                for offset in &mut extra[offsets + row + 1..after] { *offset += 6; }
                assert_eq!(check(&extra).unwrap_err().code, ErrorCode::CandidateRejected);
                let labels = words.as_mut_slice();
                // 同加一层，保留真跳变。交换两项方向也保留原来的方向总差。
                labels[at] += 1;
                labels[at + 1] += 1;
                assert_eq!(check(labels).unwrap_err().code, ErrorCode::CandidateRejected);
                labels[at] -= 1;
                labels[at + 1] -= 1;
                labels.swap(at + 4, at + 7);
                assert_eq!(check(labels).unwrap_err().code, ErrorCode::CandidateRejected);
                labels.swap(at + 4, at + 7);
                for k in [2, 3, 4, 5, 6, 7, 8, 9, 10] {
                    labels[at + k] ^= 1;
                    assert_eq!(check(labels).unwrap_err().code, ErrorCode::CandidateRejected);
                    labels[at + k] ^= 1;
                }
                check(labels)
            })
        })?;
    assert!(exercised.is_some());
    ledger.seal()
}

#[test]
fn substituted_knot_or_same_direction_wrong_source_is_rejected() -> Result<()> {
    let (a, b) = (rect(0, 5)?, rect(5, 11)?);
    let inputs = [Input::Legacy(&a), Input::Legacy(&b)];
    let ledger = account(&inputs, EMPTY, WORKING_SET_LIMIT)?;
    let exercised = with_coverage(inputs.iter().copied(), AtLeast(1), EMPTY, &ledger, true,
        |g, f, a, cover, directory| {
            let (groups, roles) = directory.unwrap();
            let mapping = Mapping::build(g, f, groups.as_slice(), roles.as_slice(), &ledger)?;
            mapping.verify(g, f, a, groups.as_slice(), roles.as_slice())?;
            let context = Context { groups: groups.as_slice(), mapping: &mapping, f, a, cover, program: None };
            with_area(g, f, a, cover, &ledger, |_, b, runs, _area| {
                let (mut words, selected) = context.draft(b, runs, &ledger, EMPTY)?;
                let check = |data: &[u32]| context.verify(b, runs, data, selected.as_slice(), &ledger, EMPTY);
                check(words.as_slice())?;
                let table = common::Table::read(words.as_slice()).unwrap();
                let cut = table.ends.iter().position(|&k| k != u32::MAX).unwrap();
                let id = 2 + table.pieces.len() + cut;
                let first = words.len() - table.labels.len() + 2;
                for pos in [id, first] {
                    words.as_mut_slice()[pos] ^= 1;
                    assert_eq!(check(words.as_slice()).unwrap_err().code, ErrorCode::CandidateRejected);
                    words.as_mut_slice()[pos] ^= 1;
                }
                check(words.as_slice())
            })
        })?;
    assert!(exercised.is_some());
    ledger.seal()
}
