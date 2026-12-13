use super::{ArcClearanceParameter, CheckedArcProfile, ArcClearanceProfile, endpoints, partition};
use crate::clearance_bounds::{CONTROL, Source};
use crate::error::{cancel_at, capacity_error, observe_at, rejected};
use crate::region_boolean::WORKING_SET_LIMIT;
use core::{cmp::Ordering, mem::size_of};
use cosmos_foundation::{CancellationToken, Error, ErrorStage, Result};
use cosmos_numeric::{RadicalWorkspace, RationalRef};
use cosmos_region_boundary::arc_profile::{Candidate, Exact, Form, Query, Root, build_chart};
use cosmos_runtime::{BudgetedScratch, ResourceLedger, resource_entry_control_cost};
use cosmos_support_checker::DirectedFragment;

/// @brief 按输入弧向独立核验每图事件，全部成功后按值交付。
/// @pre 原始输入为同一坐标系的整纳米片段，outer 为门面尚存活的控制字节。
/// @post 失败不交付部分图，释放暂存和封账后再次观察取消。
/// @complexity 至多四图、每图 14 次出现，一份调用独占字区，无并行和常驻缓存。
pub fn publish_arc_clearance_profile(
    source: DirectedFragment, target: DirectedFragment, threshold: u32,
    cancel: CancellationToken<'_>, outer: u64,
) -> Result<ArcClearanceProfile> {
    observe_at(cancel, ErrorStage::InputValidation)?;
    let query = Query::new(source, target, threshold)?;
    observe_at(cancel, ErrorStage::ResourceAdmission)?;
    let ledger = budget(outer, cancel)?;
    run(query, &ledger, cancel, || {})
}

fn run(
    query: Query, ledger: &ResourceLedger, cancel: CancellationToken<'_>, before_commit: impl FnOnce(),
) -> Result<ArcClearanceProfile> {
    let result = prepare(query, ledger, cancel);
    ledger.seal()?;
    let result = result?.into_fragment()?;
    before_commit();
    observe_at(cancel, ErrorStage::Commit)?;
    Ok(result)
}

fn prepare(
    query: Query, ledger: &ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<CheckedArcProfile> {
    let source = Source::circular(query.source())?;
    if let Some(order) = source.classify(query.target(), query.threshold())? {
        return constant(query, endpoints(query.source())?, order);
    }
    with_workspace(ledger, cancel, |work| checked_profile(query, work, cancel))
}

/// 即使省去了图内求根，两端也取原方向下逐图验证的编码。末图不强制为 1/1。
pub(crate) fn constant(
    query: Query, [first, last]: [ArcClearanceParameter; 2], order: Ordering,
) -> Result<CheckedArcProfile> {
    let mut result = CheckedArcProfile::empty(query);
    result.record(first.chart, first.root, order, Some(order), false)?;
    result.record(last.chart, last.root, order, None, false)?;
    result.verify_return()?;
    Ok(result)
}

pub(crate) fn checked_profile(
    query: Query, work: &mut Exact<'_, '_>, cancel: CancellationToken<'_>,
) -> Result<CheckedArcProfile> {
    let mut result = CheckedArcProfile::empty(query);
    for i in 0..4 {
        observe_at(cancel, ErrorStage::CandidateConstruction)?;
        let c = build_chart(query, i, work).map_err(cancel_at(ErrorStage::CandidateConstruction))?;
        observe_at(cancel, ErrorStage::CandidateValidation)?;
        if partition::verify(query, i, &c, work, &mut result)
            .map_err(cancel_at(ErrorStage::CandidateValidation))? {
            result.verify_return()?;
            return Ok(result);
        }
    }
    Err(rejected())
}

pub(super) fn compare(x: Root, y: Root) -> Result<Ordering> {
    let ledger = budget(0, CancellationToken::empty())?;
    let result = with_workspace(&ledger, CancellationToken::empty(), |work| work.compare(x, y));
    ledger.seal()?;
    result
}

pub(crate) fn with_workspace<T>(
    ledger: &ResourceLedger, cancel: CancellationToken<'_>,
    op: impl FnOnce(&mut Exact<'_, '_>) -> Result<T>,
) -> Result<T> {
    let mut words = BudgetedScratch::try_allocate_filled(ledger, Exact::words()?, 0, cancel)
        .map_err(cancel_at(ErrorStage::ResourceAdmission))?;
    op(&mut Exact::new(words.as_mut_slice(), cancel))
}

fn budget(outer: u64, cancel: CancellationToken<'_>) -> Result<ResourceLedger> {
    let borrowed = u64::try_from(cancel.borrowed_state_bytes()).map_err(|_| capacity_error())?;
    ResourceLedger::new(borrowed, controls(outer)?, WORKING_SET_LIMIT, WORKING_SET_LIMIT)
}

pub(crate) fn controls(outer: u64) -> Result<u64> {
    // 四图顺序复用。全量结果和各层返回槽、候选、插值、排序与独立验证同时保守计入。
    let geometry = size_of::<(
        ResourceLedger, Result<ResourceLedger>, [Query; 20], [Result<Candidate>; 4],
        [Result<ArcClearanceProfile>; 4], [Result<CheckedArcProfile>; 14], [Form; 48], [Option<Root>; 14], [Root; 64],
        [usize; 160], [i128; 256],
    )>() as u64;
    // 至多两个底根。判号递归、实值行号、整数叶子、暂存所有权和错误返回均在内。
    let numeric = size_of::<(
        [RadicalWorkspace<'_, '_, '_>; 4], [Option<RationalRef<'_, '_>>; 192],
        [usize; 320], [[u32; 4]; 48], [Exact<'_, '_>; 8],
        [Result<BudgetedScratch<'_, u32>>; 4], [CancellationToken<'_>; 32], [Error; 32],
    )>() as u64;
    [outer, geometry, numeric, CONTROL, resource_entry_control_cost::<u32>()?]
        .into_iter().try_fold(0, |sum, bytes| u64::checked_add(sum, bytes).ok_or_else(capacity_error))
}

#[cfg(test)]
mod tests {
    use super::*;
    use cosmos_foundation::{CancellationState, ErrorCode};
    use cosmos_intersection::ArcDirection;
    use cosmos_runtime::LedgerState;

    fn example() -> Query {
        let source = DirectedFragment::Arc {
            start: [5, 0], end: [0, -5], center: [0, 0], direction: ArcDirection::Counterclockwise,
        };
        let target = DirectedFragment::Segment { start: [-8, 6], end: [8, -6] };
        Query::new(source, target, 5).unwrap()
    }

    #[test]
    fn reject_false_geometry_wrong_chart_and_missing_double_root() {
        let query = example();
        let ledger = budget(0, CancellationToken::empty()).unwrap();
        with_workspace(&ledger, CancellationToken::empty(), |work| {
            let check = |c: &Candidate, i, w: &mut Exact<'_, '_>| {
                partition::verify(query, i, c, w, &mut CheckedArcProfile::empty(query))
            };
            let reject = |c: &Candidate, i, w: &mut Exact<'_, '_>| {
                assert_eq!(check(c, i, w).unwrap_err().code, ErrorCode::CandidateRejected);
            };
            let mut c = build_chart(query, 0, work)?;
            assert!(!check(&c, 0, work)?);
            reject(&c, 1, work);
            let original = c.chart;
            c.chart.last = true;
            reject(&c, 0, work);
            c.chart = original;
            c.chart.w[1] = -5;
            reject(&c, 0, work);
            c.chart = original;
            c.chart.limit = Root::ratio(1, 2);
            reject(&c, 0, work);
            c.chart = original;
            c.union = true;
            reject(&c, 0, work);
            c.union = false;
            let forms = c.forms;
            c.forms[0].a = i128::MAX;
            reject(&c, 0, work);
            c.forms = forms;
            c.forms[4].h = -c.forms[4].h;
            reject(&c, 0, work);
            c.forms = forms;

            let order = c.order;
            // 上侧带在 t=1/2 有一个二重根。替换成同值另一支不会改变排序和总数。
            let k = order[..c.len].iter().position(|&v| v == 10).unwrap();
            assert!(order[..c.len].contains(&11));
            c.order[k] = 11;
            reject(&c, 0, work);
            c.order = order;
            c.order.swap(0, c.len - 1);
            reject(&c, 0, work);
            c.order = order;
            c.order[0] = u8::MAX;
            reject(&c, 0, work);
            c.order = order;
            c.len -= 1;
            reject(&c, 0, work);
            Ok(())
        }).unwrap();
        ledger.seal().unwrap();
    }

    #[test]
    fn resource_failure_and_late_cancellation_seal_the_ledger() {
        let fixed = controls(0).unwrap();
        let limited = ResourceLedger::new(0, fixed, fixed, fixed).unwrap();
        let err = run(example(), &limited, CancellationToken::empty(), || {
            panic!("资源不足不能到达提交")
        }).err().unwrap();
        assert_eq!(err.code, ErrorCode::BudgetExceeded);
        let state = CancellationState::new();
        let ledger = budget(0, state.token()).unwrap();
        assert_eq!(ledger.snapshot().borrowed, state.token().borrowed_state_bytes() as u64);
        let err = run(example(), &ledger, state.token(), || {
            assert!(ledger.snapshot().high_water > fixed);
            state.request_cancel();
        }).err().unwrap();
        assert_eq!((err.code, err.stage), (ErrorCode::Cancelled, Some(ErrorStage::Commit)));
        for book in [limited.snapshot(), ledger.snapshot()] {
            assert_eq!(book.state, LedgerState::Sealed);
            assert_eq!(book.pending, 0);
            assert_eq!(book.used, book.exit);
        }
    }

    #[test]
    fn arc_profile_rejects_a_fake_endpoint_on_an_unrestricted_circle() {
        use cosmos_pointset_checker::{Point, RawPoint32};
        use cosmos_region_boundary::ClearanceSupport;
        let [center, through] = [0, 1].map(|x| Point::try_from_i32(RawPoint32::new(x, x)).unwrap());
        let support = ClearanceSupport::Circle { center, through };
        let query = Query::on_path(example().source(), support, 2).unwrap();
        let ledger = budget(0, CancellationToken::empty()).unwrap();
        with_workspace(&ledger, CancellationToken::empty(), |work| {
            let mut c = build_chart(query, 0, work)?;
            let verify = |c: &Candidate, w: &mut Exact<'_, '_>| {
                partition::verify(query, 0, c, w, &mut CheckedArcProfile::empty(query))
            };
            verify(&c, work)?;
            let prior = c.forms[0];
            c.forms[0] = c.forms[4];
            assert_eq!(verify(&c, work).unwrap_err().code, ErrorCode::CandidateRejected);
            c.forms[0] = prior;
            c.forms[5].h = 4;
            assert_eq!(verify(&c, work).unwrap_err().code, ErrorCode::CandidateRejected);
            Ok(())
        }).unwrap();
        ledger.seal().unwrap();
    }
}
