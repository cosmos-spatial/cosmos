use super::*;
use cosmos_foundation::CancellationState;
use cosmos_runtime::LedgerState;
use cosmos_support_checker::DirectedFragment;


const TOKEN: CancellationToken<'static> = CancellationToken::empty();

fn rectangle(left: i32, right: i32) -> PublishedRegion {
    let vertices = [[left, 0], [right, 0], [right, 10], [left, 10]];
    let boundary = core::array::from_fn::<_, 4, _>(|i| DirectedFragment::Segment {
        start: vertices[i], end: vertices[(i + 1) % 4],
    });
    super::super::publish_integer_contours(&[&boundary], None, TOKEN, 0).unwrap()
}

#[test]
fn repeated_region_aliases_count_one_borrowed_payload_and_keep_every_step() {
    use MaterialBooleanOperation::{SymmetricDifference, Union};
    let area = rectangle(0, 10);
    let repeated = [(SymmetricDifference, &area); 129];
    let borrowed = area.borrowed_bytes().unwrap();
    let directory = core::mem::size_of_val(&repeated) as u64;
    let fixed = control_bytes(0).unwrap();
    let count = repeated.len();
    let repeat = || repeated.into_iter();
    let measured = input::measure(repeat(), count, directory, None, fixed, WORKING_SET_LIMIT, TOKEN).unwrap();
    assert_eq!(measured, borrowed + directory);
    let ledger = ResourceLedger::new(measured, fixed, WORKING_SET_LIMIT, WORKING_SET_LIMIT).unwrap();
    let result = run(repeat(), count, Some(SymmetricDifference), directory, &ledger, TOKEN, || {}).unwrap();
    assert_eq!(result.edge_count(), area.edge_count());
    let snapshot = ledger.snapshot();
    assert_eq!(snapshot.borrowed, measured);
    assert_eq!(snapshot.state, LedgerState::ClosedWithResult);

    let chain = |even| {
        let len = if even { 129 } else { 128 };
        let operations = repeated[..len].iter().copied();
        evaluate_published_region_chain(&area, operations, TOKEN, directory, 0).unwrap()
    };
    assert!(chain(true).edge_count() == 0);
    assert_eq!(chain(false).edge_count(), 4);
    assert_eq!(boolean_many_published_regions([&area, &area].into_iter(), Union, TOKEN, directory, 0)
        .unwrap().edge_count(), 4);

    let alias = area.try_retain().unwrap();
    let shared = [(SymmetricDifference, &area), (SymmetricDifference, &alias)];
    let directory = core::mem::size_of_val(&shared) as u64;
    let shared_bytes = input::measure(shared.into_iter(), 2, directory, None, fixed, WORKING_SET_LIMIT, TOKEN).unwrap();
    assert_eq!(shared_bytes, borrowed + size_of::<PublishedRegion>() as u64 + directory);
    let ledger = ResourceLedger::new(shared_bytes, fixed, WORKING_SET_LIMIT, WORKING_SET_LIMIT).unwrap();
    let result = run(shared.into_iter(), 2, Some(SymmetricDifference), directory, &ledger, TOKEN, || {}).unwrap();
    assert_eq!(result.edge_count(), 0);
}

#[test]
fn preparation_admits_resident_sources_before_writing_the_occurrence_directory() {
    use MaterialBooleanOperation::Union;
    use core::cell::Cell;

    let a = rectangle(0, 10);
    let b = rectangle(10, 20);
    let rows = [(Union, &a), (Union, &b), (Union, &a)];
    let count = rows.len();
    let source = a.borrowed_bytes().unwrap() + b.borrowed_bytes().unwrap();
    let directory = core::mem::size_of_val(&rows) as u64;
    let fixed = control_bytes(0).unwrap();
    let limit = source + directory + fixed + input::directory_bytes(count).unwrap();
    let visited = Cell::new(0);
    let instrumented = || rows.into_iter().inspect(|_| visited.set(visited.get() + 1));
    let resident = fixed + source;
    let error = input::measure(instrumented(), count, directory, Some(source), resident, limit - 1, TOKEN).unwrap_err();
    assert_eq!(error.code, ErrorCode::BudgetExceeded);
    assert_eq!(visited.get(), 0);
    assert_eq!(input::measure(instrumented(), count, directory, Some(source), resident, limit, TOKEN).unwrap(), source + directory);
    assert_eq!(visited.get(), count);
    assert!(input::measure(rows.into_iter(), count, directory, Some(source - 1), resident, limit, TOKEN).is_err());

    // 乱序重复的相邻上界超过这个小账。无申请后备取真实并集后，恰好容纳目录。
    assert_eq!(input::measure(rows.into_iter(), count, directory, None, fixed, limit, TOKEN).unwrap(), source + directory);
    let native = input::measure(rows.into_iter(), count, directory, None, fixed, limit - 1, TOKEN).unwrap_err();
    assert_eq!(native.code, ErrorCode::BudgetExceeded);
}

#[test]
fn budget_below_peak_and_late_cancellation_release_unpublished_region() {
    use MaterialBooleanOperation::{Difference, SymmetricDifference, Union};
    let seed = rectangle(0, 10);
    let mask = rectangle(4, 12);
    let rows = [(Union, &seed), (Difference, &mask), (SymmetricDifference, &seed)];
    let count = rows.len();
    let directory = core::mem::size_of_val(&rows) as u64;
    let fixed = control_bytes(0).unwrap();
    let borrowed = input::measure(rows.into_iter(), count, directory, None, fixed, WORKING_SET_LIMIT, TOKEN).unwrap();
    let ledger = |reserved| ResourceLedger::new(borrowed, fixed, reserved, WORKING_SET_LIMIT).unwrap();

    let success = ledger(WORKING_SET_LIMIT);
    let result = run(rows.into_iter(), count, None, directory, &success, TOKEN, || {}).unwrap();
    assert_eq!(result.edge_count(), 4);
    let committed = success.snapshot();
    assert_eq!(committed.state, LedgerState::ClosedWithResult);
    assert!(committed.high_water > borrowed + committed.used);
    let tight = ledger(committed.high_water - 1);
    let error = run(rows.into_iter(), count, None, directory, &tight, TOKEN, || {
        panic!("预算不足不得达到移交");
    }).err().unwrap();
    assert_eq!(error.code, ErrorCode::BudgetExceeded);

    let state = CancellationState::new();
    let cancelled = ledger(WORKING_SET_LIMIT);
    let error = run(rows.into_iter(), count, None, directory, &cancelled, state.token(), || {
        let before = cancelled.snapshot();
        assert_eq!((before.state, before.used, before.pending), (LedgerState::Open, committed.used, 0));
        state.request_cancel();
    }).err().unwrap();
    assert_eq!(error.code, ErrorCode::Cancelled);
    assert_eq!(cancelled.snapshot().high_water, committed.high_water);
    for failed in [&tight, &cancelled] {
        let after = failed.snapshot();
        assert_eq!((after.state, after.used, after.pending), (LedgerState::Sealed, fixed, 0));
    }
    println!("工作集实际借用 {borrowed} B，受控峰值 {} B，成功载荷 {} B",
        committed.high_water, committed.used - fixed);
    drop((seed, mask, success));
    assert_eq!(result.edge_count(), 4);
}

#[test]
fn cancellation_between_distinct_empty_region_projections_stops_the_next_role() {
    use super::super::input::Projection;
    use cosmos_intersection::QuadraticInputLimbs;
    use cosmos_support_checker::{ProjectionEdge, PublishedGeometryProjection, with_projected_fragments};
    use core::cell::Cell;

    struct EmptySource<'a> {
        projection: Projection<'a>,
        state: &'a CancellationState,
        visits: &'a Cell<usize>,
        cancel_after: usize,
    }

    impl PublishedGeometryProjection for EmptySource<'_> {
        fn point_count(&self) -> usize { self.projection.point_count() }
        fn edge_count(&self) -> usize { self.projection.edge_count() }

        fn point_limbs(&self, index: usize, cancel: CancellationToken<'_>) -> Result<[QuadraticInputLimbs<'_>; 2]> {
            self.projection.point_limbs(index, cancel)
        }

        fn visit_edges<'a>(
            &'a self, cancel: CancellationToken<'_>, visit: impl FnMut(ProjectionEdge<'a>) -> Result<()>,
        ) -> Result<()> {
            self.projection.visit_edges(cancel, visit)?;
            let visited = self.visits.get() + 1;
            self.visits.set(visited);
            if visited == self.cancel_after { self.state.request_cancel(); }
            Ok(())
        }
    }

    const ROLES: usize = 33;
    const CANCEL_AFTER: usize = 17;
    let published: [PublishedRegion; ROLES] =
        core::array::from_fn(|_| super::super::publish_integer_contours(&[], None, TOKEN, 0).unwrap());
    assert!(published.iter().all(|region| region.point_count() == 0 && region.edge_count() == 0 && region.walk_count() == 0));
    let borrowed = published.iter().map(|region| region.borrowed_bytes().unwrap()).sum();
    let ledger = ResourceLedger::new(borrowed, control_bytes(0).unwrap(), WORKING_SET_LIMIT, WORKING_SET_LIMIT).unwrap();
    let state = CancellationState::new();
    let visits = Cell::new(0usize);
    let sources = published.each_ref().map(|input| EmptySource {
        projection: Projection { input }, state: &state, visits: &visits, cancel_after: CANCEL_AFTER,
    });
    let result: Result<()> = with_projected_fragments(&sources, &ledger, state.token(), |_, _| {
        panic!("已取消的空源批不得进入消费")
    });
    let error = result.err().unwrap();
    assert_eq!(error.code, ErrorCode::Cancelled);
    assert_eq!(visits.get(), CANCEL_AFTER);
    ledger.seal().unwrap();
}
