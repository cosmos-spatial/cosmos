use super::*;
use crate::{DirectedFragment, PublishedRegion, publish_integer_contours};
use crate::algebraic::general::offset_published_region;
use core::mem::{size_of, size_of_val};
use cosmos_foundation::CancellationState;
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
    budget::budget(inputs.iter().copied(), token, size_of_val(inputs) as u64, 0, limit)
}

#[test]
fn alias_mapping_counts_and_ranges_are_bound_to_the_actual_positions() -> Result<()> {
    let (a, b) = (rect(0, 4)?, rect(0, 4)?);
    let inputs = [Input::Legacy(&a), Input::Legacy(&b), Input::Legacy(&a)];
    let ledger = account(&inputs, EMPTY, WORKING_SET_LIMIT)?;
    {
        let (mut groups, _) = layers::group(inputs.iter().copied(), EMPTY, &ledger)?;
        let g = groups.as_mut_slice();
        assert_eq!(g.len(), 2);
        let i = g.iter().position(|group| group.count == 2).unwrap();
        let verify = |groups: &[Group<'_>], map: [usize; 3]| {
            layers::verify_groups(inputs.iter().copied(), groups, &map, &ledger, EMPTY)
        };
        let map = [i, i ^ 1, i];
        verify(g, map)?;
        assert_eq!(verify(g, [i ^ 1, i, i]).unwrap_err().code, ErrorCode::CandidateRejected);
        g[i].count = 1;
        g[i ^ 1].count = 2;
        assert_eq!(verify(g, map).unwrap_err().code, ErrorCode::CandidateRejected);
        g[i].count = 2;
        g[i ^ 1].count = 1;
        g[0].end -= 1;
        assert_eq!(verify(g, map).unwrap_err().code, ErrorCode::CandidateRejected);
    }
    ledger.seal()
}

#[test]
fn neutral_wall_has_a_real_jump_with_a_repeated_neighbor() -> Result<()> {
    let (left, right) = (rect(0, 4)?, rect(4, 8)?);
    let inputs = [Input::Legacy(&left), Input::Legacy(&right), Input::Legacy(&left)];
    let ledger = account(&inputs, EMPTY, WORKING_SET_LIMIT)?;
    {
        let mut g = Geometry::new(&ledger, EMPTY)?;
        let (groups, _) = layers::group(inputs.iter().copied(), EMPTY, &ledger)?;
        let groups = groups.as_slice();
        let f = layers::stage(&mut g, groups, &ledger)?;
        layers::bind(&mut g, &f, groups)?;
        let a = Arrangement::construct(&mut g, &f, &ledger)?;
        check::embedding(&mut g, &f, &a, &ledger)?;
        let mut delta = weights::jumps(&mut g, &f, &a, groups, &ledger)?;
        let wall = a.atoms.as_slice().iter().position(|e| e.delta == 0).unwrap();
        let real = delta.as_slice()[wall];
        assert_eq!(real.abs(), 1);
        delta.as_mut_slice()[wall] = 0;
        let err = weights::verify(&mut g, &f, &a, groups, delta.as_slice(), &ledger).unwrap_err();
        assert_eq!(err.code, ErrorCode::CandidateRejected);
        delta.as_mut_slice()[wall] = real;
        weights::verify(&mut g, &f, &a, groups, delta.as_slice(), &ledger)?;
        let jump = |i: usize| [delta.as_slice()[i], 0];
        let mut c = Coverage::build_with(&mut g, &f, &a, &ledger, 0b1010, jump)?;
        c.verify_with(&mut g, &a, &f, &ledger, |[inside, _]| inside, [3, 0], jump)?;
        c.project_depth(|depth| depth == 1, EMPTY)?;
        verify_selection(&c, Exactly(1), EMPTY)?;
        assert_eq!(verify_selection(&c, Exactly(2), EMPTY).unwrap_err().code, ErrorCode::CandidateRejected);
    }
    ledger.seal()
}

#[test]
fn multiple_offset_owners_share_their_original_and_its_control_only_once() -> Result<()> {
    let a = rect(0, 8)?;
    let b = offset_published_region(&a, 1, EMPTY)?;
    let c = offset_published_region(&a, 2, EMPTY)?;
    let inputs = [Input::Legacy(&a), Input::Algebraic(&b), Input::Algebraic(&c), Input::Algebraic(&b)];
    let state = CancellationState::new();
    let token = state.token();
    let ledger = account(&inputs, token, WORKING_SET_LIMIT)?;
    let borrowed = a.borrowed_bytes()? + b.boundary_borrowed_bytes()? + c.boundary_borrowed_bytes()?
        + (size_of_val(&inputs) + token.borrowed_state_bytes()) as u64;
    assert_eq!(ledger.snapshot().borrowed, borrowed);
    let result = execute(inputs.iter().copied(), Exactly(3), token, &ledger, || {})?;
    assert!(result.piece_count() > 0);
    assert_eq!(ledger.snapshot().state, LedgerState::ClosedWithResult);
    let peak = ledger.snapshot().high_water;
    let low = account(&inputs, token, peak - 1)?;
    let failure = execute(inputs.iter().copied(), Exactly(3), token, &low, || panic!("不得提交")).err().unwrap();
    assert_eq!(failure.code, ErrorCode::BudgetExceeded);
    let stop = account(&inputs, token, peak)?;
    let failure = execute(inputs.iter().copied(), Exactly(3), token, &stop, || state.request_cancel()).err().unwrap();
    assert_eq!((failure.code, failure.stage), (ErrorCode::Cancelled, Some(ErrorStage::Commit)));
    for s in [low.snapshot(), stop.snapshot()] {
        assert_eq!((s.state, s.used, s.pending), (LedgerState::Sealed, s.exit, 0));
    }
    std::println!("三层覆盖受控峰值 {peak} 字节");
    Ok(())
}

#[test]
fn tight_budget_measures_more_than_one_page_of_distinct_owner_ranges() -> Result<()> {
    let owners: std::vec::Vec<_> = (0..137).map(|_| PublishedAlgebraicRegion::empty()).collect();
    let mut inputs: std::vec::Vec<_> = owners.iter().rev().map(Input::Algebraic).collect();
    inputs.extend(owners.iter().map(Input::Algebraic));
    let regular = account(&inputs, EMPTY, WORKING_SET_LIMIT)?;
    let bytes = 137 * size_of::<PublishedAlgebraicRegion>() + size_of_val(inputs.as_slice());
    assert_eq!(regular.snapshot().borrowed, bytes as u64);
    let just = regular.snapshot().high_water;
    regular.seal()?;
    let tight = account(&inputs, EMPTY, just)?;
    assert_eq!(tight.snapshot().borrowed, bytes as u64);
    tight.seal()?;
    assert_eq!(account(&inputs, EMPTY, just - 1).err().unwrap().code, ErrorCode::BudgetExceeded);
    Ok(())
}
