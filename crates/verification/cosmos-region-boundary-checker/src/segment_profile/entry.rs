use super::{CheckedProfile, ClearanceProfile, partition};
use crate::clearance_bounds::{CONTROL, Source};
use crate::error::{cancel_at, capacity_error, observe_at};
use crate::region_boolean::WORKING_SET_LIMIT;
use core::{cmp::Ordering, mem::size_of};
use cosmos_foundation::{CancellationToken, Error, ErrorStage, Result};
use cosmos_numeric::{RadicalWorkspace, RationalRef};
use cosmos_pointset_checker::Point;
use cosmos_region_boundary::segment_profile::{
    Candidate, Exact, Factor, Parameter, Query, Square, build_events,
};
use cosmos_runtime::{BudgetedScratch, ResourceLedger, resource_entry_control_cost};
use cosmos_support_checker::DirectedFragment;

/// @brief 独立核验单条有向路径对单个闭目标的三态净距分段，结果按值保存。
/// @pre 路径与目标属于同一 P0 坐标系。outer 为 SDK 边界仍存活的控制对象字节。
/// @post 输入验证先于几何早出。数值暂存归还、账目封闭且提交观察成功后才交付。
/// @complexity 至多 12 次出现。固定规模控制和一个受控比较区，单调用独占，无后台工作。
pub fn publish_segment_clearance_profile(
    source: [Point; 2], target: DirectedFragment, threshold: u32,
    cancel: CancellationToken<'_>, outer: u64,
) -> Result<ClearanceProfile> {
    observe_at(cancel, ErrorStage::InputValidation)?;
    let query = Query::new(source, target, threshold)?;
    observe_at(cancel, ErrorStage::ResourceAdmission)?;
    let ledger = budget(outer, cancel)?;
    run(query, &ledger, cancel, || {})
}

fn run(
    query: Query, ledger: &ResourceLedger, cancel: CancellationToken<'_>, before_commit: impl FnOnce(),
) -> Result<ClearanceProfile> {
    let result = prepare(query, ledger, cancel);
    ledger.seal()?;
    let result = result?.into_fragment()?;
    before_commit();
    observe_at(cancel, ErrorStage::Commit)?;
    Ok(result)
}

pub(super) fn prepare(
    query: Query, ledger: &ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<CheckedProfile> {
    let source = Source::line(query.path())?;
    if let Some(result) = by_bound(source, query)? { return Ok(result); }
    with_workspace(ledger, cancel, |work| checked_profile(query, work, cancel))
}

/// 全程严格近或远时保留两个参数端，静止路径同样如此。
pub(super) fn by_bound(source: Source, query: Query) -> Result<Option<CheckedProfile>> {
    let s = u64::from(query.threshold());
    let order = if s * s > 8_000_000_000_000_000_000 {
        // 任一输入给出的支撑点与整条直段均在 P0 窗内。
        // 此上界还保护下游精确路径的判别式容量，不依赖候选选路。
        Ordering::Less
    } else {
        let Some(order) = source.classify(query.target(), query.threshold())? else { return Ok(None) };
        order
    };
    let mut result = CheckedProfile::empty(query);
    result.push(Parameter::ratio(0, 1), order, Some(order))?;
    result.push(Parameter::ratio(1, 1), order, None)?;
    Ok(Some(result))
}

/// 单对及批量调用共同使用同一个签发边界。超界阈值已由端点上界处理。
pub(super) fn checked_profile(
    query: Query, work: &mut Exact<'_, '_>, cancel: CancellationToken<'_>,
) -> Result<CheckedProfile> {
    observe_at(cancel, ErrorStage::CandidateConstruction)?;
    let candidate = build_events(query, work).map_err(cancel_at(ErrorStage::CandidateConstruction))?;
    observe_at(cancel, ErrorStage::CandidateValidation)?;
    partition::verify(query, &candidate, work).map_err(cancel_at(ErrorStage::CandidateValidation))
}

pub(super) fn compare(x: Parameter, y: Parameter) -> Result<Ordering> {
    let ledger = budget(0, CancellationToken::empty())?;
    let result = with_workspace(&ledger, CancellationToken::empty(), |work| work.compare(x, y));
    ledger.seal()?;
    result
}

pub(super) fn with_workspace<T>(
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

pub(super) fn controls(outer: u64) -> Result<u64> {
    // 按完整输入值、候选、根序、结果和正常/失败返回槽计。构造与核验顺序复用字区。
    let geometry = size_of::<(
        ResourceLedger, Result<ResourceLedger>,
        [Query; 16], [Result<Candidate>; 4], [Factor; 24], [Result<ClearanceProfile>; 4], [Result<CheckedProfile>; 12],
        [Option<Parameter>; 14], [Parameter; 48], [Square; 16], [usize; 128], [i128; 160],
    )>() as u64;
    // 两底根的判号递归至多三层。每层按完整掩码表、操作数及传递槽保守计。
    let numeric = size_of::<(
        [RadicalWorkspace<'_, '_, '_>; 4], [Option<RationalRef<'_, '_>>; 192],
        [usize; 256], [[u32; 4]; 32], [Exact<'_, '_>; 8],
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
    use cosmos_pointset_checker::RawPoint32;
    use cosmos_runtime::LedgerState;

    fn example() -> Query {
        let m = 1_000_000_000;
        let source = [-m, m].map(|v| Point::try_from_i32(RawPoint32::new(v, v)).unwrap());
        let target = DirectedFragment::Arc {
            start: [m, m - 1], end: [m - 1, m], center: [-m, -m],
            direction: ArcDirection::Counterclockwise,
        };
        Query::new(source, target, 2_828_427_124).unwrap()
    }

    #[test]
    fn segment_profile_rejects_missing_coincident_roots_and_false_constraints() {
        let ledger = budget(0, CancellationToken::empty()).unwrap();
        let query = example();
        with_workspace(&ledger, CancellationToken::empty(), |work| {
            let mut c = build_events(query, work)?;
            assert_eq!(c.len, 12);
            partition::verify(query, &c, work)?;

            let original = c.order;
            let reject = |item: &Candidate, exact: &mut Exact<'_, '_>| {
                let error = partition::verify(query, item, exact).err().unwrap();
                assert_eq!(error.code, ErrorCode::CandidateRejected);
            };
            // 两个方向界都在 t=0。仅检验参数值和总数无法发现同秩替换。
            let start = c.order.iter().position(|&v| v == 6).unwrap();
            c.order[start] = 8;
            reject(&c, work);
            c.order = original;
            c.order.swap(0, 11);
            reject(&c, work);
            c.order = original;
            c.order[0] = u8::MAX;
            reject(&c, work);
            c.order = original;
            c.len = 11;
            reject(&c, work);
            c.len = 12;
            c.union = true;
            reject(&c, work);
            c.union = false;
            let Factor::Convex { square, .. } = &mut c.factors[5] else { panic!("缺少内界") };
            square.v = -square.v;
            reject(&c, work);
            Ok(())
        }).unwrap();
        ledger.seal().unwrap();
    }

    #[test]
    fn segment_profile_budget_and_commit_cancel_release_all_scratch() {
        let fixed = controls(0).unwrap();
        let limited = ResourceLedger::new(0, fixed, fixed, fixed).unwrap();
        let error = run(example(), &limited, CancellationToken::empty(), || {
            panic!("预算失败不得到达提交")
        }).err().unwrap();
        assert_eq!(error.code, ErrorCode::BudgetExceeded);
        let cancel = CancellationState::new();
        let ledger = budget(0, cancel.token()).unwrap();
        assert_eq!(ledger.snapshot().borrowed, cancel.token().borrowed_state_bytes() as u64);
        let error = run(example(), &ledger, cancel.token(), || {
            assert!(ledger.snapshot().high_water > fixed);
            cancel.request_cancel();
        }).err().unwrap();
        assert_eq!((error.code, error.stage), (ErrorCode::Cancelled, Some(ErrorStage::Commit)));
        for book in [limited.snapshot(), ledger.snapshot()] {
            assert_eq!(book.state, LedgerState::Sealed);
            assert_eq!(book.used, book.exit);
            assert_eq!(book.pending, 0);
        }
    }

    #[test]
    fn segment_profile_circle_rejects_a_false_sector_or_inner_boundary() {
        use cosmos_region_boundary::ClearanceSupport;
        let [center, through] = [0, 5].map(|x| Point::try_from_i32(RawPoint32::new(x, 0)).unwrap());
        let circle = ClearanceSupport::Circle { center, through };
        let query = Query::from_support([center, through], circle, 3).unwrap();
        let ledger = budget(0, CancellationToken::empty()).unwrap();
        with_workspace(&ledger, CancellationToken::empty(), |work| {
            let mut c = build_events(query, work)?;
            partition::verify(query, &c, work)?;
            c.factors[3] = Factor::Constant(Ordering::Less);
            let err = partition::verify(query, &c, work).err().unwrap();
            assert_eq!(err.code, ErrorCode::CandidateRejected);
            c.factors[3] = Factor::Constant(Ordering::Greater);
            c.factors[5] = c.factors[4];
            let err = partition::verify(query, &c, work).err().unwrap();
            assert_eq!(err.code, ErrorCode::CandidateRejected);
            Ok(())
        }).unwrap();
        ledger.seal().unwrap();
    }
}
