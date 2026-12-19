//! 一次完整排列按所有材料的开面覆盖层数选择结果。
pub(in crate::algebraic::general) mod budget;
mod chain;
pub use chain::evaluate_published_mixed_chain;
mod layers;
mod rule;
mod trace;
pub use trace::{
    PublishedMixedChainTrace, RegionChainSide, RegionChainSource, RegionChainSpan, RegionChainWrite,
    trace_published_mixed_chain,
};
pub use trace::{PublishedRegionCoverageTrace, RegionCoverageSource, RegionCoverageSpan, trace_published_region_coverage};
mod weights;
#[cfg(test)]
mod tests;

pub use rule::RegionCoverage;
use super::{
    Arrangement, Coverage, Geometry, Input, PublishedAlgebraicRegion, WORKING_SET_LIMIT,
    check, fixed_control, prepare_area, source,
};
use crate::algebraic::general::{buffer::filled, generate::Fragments};
use crate::error::{cancel_at, capacity_error, observe_at, require};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, ErrorStage, Result};
use cosmos_runtime::{PreparedResult, ResourceLedger};
use layers::Group;
use RegionCoverage::{AtLeast, Exactly, Odd};

/// @brief 对每个输入位置的二维正则闭材料计一层，选定开面并取闭包。
/// @pre 库内只接受稳定、可重放的只读切片投影。副本给出相同次序、身份和长度，
/// input_bytes 计完整切片，outer 计调用方控制。各输入均已发布且使用相同坐标系。
/// @post 仅共点共边不产生叠层面积。零阈值为合同错误。空族或超过份数的正阈值给空。
/// 取消、工作集、容量、精确运算和检查失败无部分结果，成功后结果独立于借用。
/// @complexity N 个位置常规目录 O(N log(N+1))，限额后备见 budget。以 E 条唯一来源边
/// 做 O(E log(N+1)) 次反查比较，排列按实际候选、事件和位长计。每面仅两列存储。
/// @thread_safety 同步只读。动态目录和执行暂存各自在受控账目中，不跨阶段常驻。
pub fn published_region_coverage<'a>(
    inputs: impl ExactSizeIterator<Item = Input<'a>> + Clone, rule: RegionCoverage,
    cancel: CancellationToken<'_>, input_bytes: u64, outer: u64,
) -> Result<PublishedAlgebraicRegion> {
    observe_at(cancel, ErrorStage::InputValidation)?;
    check_rule(rule)?;
    let ledger = budget::budget(inputs.clone(), cancel, input_bytes, outer, WORKING_SET_LIMIT)
        .map_err(cancel_at(ErrorStage::ResourceAdmission))?;
    execute(inputs, rule, cancel, &ledger, || {})
}

fn check_rule(rule: RegionCoverage) -> Result<()> {
    match rule {
        AtLeast(0) | Exactly(0) => Err(Error::new(ErrorCode::ContractMismatch)),
        _ => Ok(()),
    }
}

fn execute<'a>(
    inputs: impl ExactSizeIterator<Item = Input<'a>> + Clone, rule: RegionCoverage,
    cancel: CancellationToken<'_>, ledger: &ResourceLedger, before_commit: impl FnOnce(),
) -> Result<PublishedAlgebraicRegion> {
    finish(prepare(inputs, rule, cancel, ledger), cancel, ledger, before_commit)
}

/// 两类选面在动态暂存已归还后，用同一规则完成空结果或冻结结果的最后移交。
fn finish<'l>(
    pending: Result<Option<PreparedResult<'l, u32>>>, cancel: CancellationToken<'_>,
    ledger: &'l ResourceLedger, before_commit: impl FnOnce(),
) -> Result<PublishedAlgebraicRegion> {
    let result = pending.and_then(|prepared| {
        before_commit();
        observe_at(cancel, ErrorStage::Commit)?;
        let Some(prepared) = prepared else {
            ledger.seal()?;
            return Ok(PublishedAlgebraicRegion::empty());
        };
        prepared.finish_for_return().map(PublishedAlgebraicRegion::from_general).map_err(|(error, _)| error)
    });
    if result.is_err() { ledger.seal()?; }
    result
}

fn prepare<'a, 'l>(
    inputs: impl ExactSizeIterator<Item = Input<'a>> + Clone, rule: RegionCoverage,
    cancel: CancellationToken<'_>, ledger: &'l ResourceLedger,
) -> Result<Option<PreparedResult<'l, u32>>> {
    with_coverage(inputs, rule, cancel, ledger, false, |g, f, a, cover, _| {
        prepare_area(g, f, a, cover, ledger)
    })
}

type Directory<'l, 'a> = (
    cosmos_runtime::BudgetedScratch<'l, Group<'a>>, cosmos_runtime::BudgetedScratch<'l, usize>,
);

/// 两个入口在同一套实际层数与选面核验之后才消费成品。普通路径仍在传播前释放分组。
fn with_coverage<'a, 'l, T>(
    inputs: impl ExactSizeIterator<Item = Input<'a>> + Clone, rule: RegionCoverage,
    cancel: CancellationToken<'_>, ledger: &'l ResourceLedger, trace: bool,
    consume: impl FnOnce(&mut Geometry<'l, '_>, &Fragments<'l>, &Arrangement<'l>, &Coverage<'l, 2>,
        Option<Directory<'l, 'a>>) -> Result<Option<T>>,
) -> Result<Option<T>> {
    let construct = cancel_at(ErrorStage::CandidateConstruction);
    let validate = cancel_at(ErrorStage::CandidateValidation);
    let n = inputs.len();
    if n == 0 || matches!(rule, AtLeast(k) | Exactly(k) if k > n) { return Ok(None); }
    let limit = i64::try_from(n).map_err(|_| capacity_error())?;
    let (groups, roles) = layers::group(inputs, cancel, ledger).map_err(construct)?;
    let roles = trace.then_some(roles);
    if groups.as_slice().last().is_none_or(|group| group.end == 0) { return Ok(None); }
    let mut g = Geometry::new(ledger, cancel).map_err(construct)?;
    let f = layers::stage(&mut g, groups.as_slice(), ledger).map_err(construct)?;
    layers::bind(&mut g, &f, groups.as_slice()).map_err(validate)?;
    // 同一展平列表中可能有任意多块独立材料互相横穿，不能跳过同侧相遇。
    let a = Arrangement::construct(&mut g, &f, ledger).map_err(construct)?;
    check::embedding(&mut g, &f, &a, ledger).map_err(validate)?;
    let delta = weights::jumps(&mut g, &f, &a, groups.as_slice(), ledger).map_err(construct)?;
    weights::verify(&mut g, &f, &a, groups.as_slice(), delta.as_slice(), ledger).map_err(validate)?;
    let directory = roles.map(|positions| (groups, positions));
    let jump = |i: usize| [delta.as_slice()[i], 0];
    let mut cover = Coverage::build_with(&mut g, &f, &a, ledger, 0b1010, jump).map_err(construct)?;
    cover.verify_with(&mut g, &a, &f, ledger, |[inside, _]| inside, [limit, 0], jump).map_err(validate)?;
    drop(delta);
    cover.project_depth(|d| choose(rule, d), cancel).map_err(construct)?;
    verify_selection(&cover, rule, cancel).map_err(validate)?;
    consume(&mut g, &f, &a, &cover, directory).map_err(construct)
}

fn choose(rule: RegionCoverage, depth: i64) -> bool {
    // 通过范围核验，层数至多是切片长度。
    match rule {
        AtLeast(k) => depth as usize >= k,
        Exactly(k) => depth as usize == k,
        Odd => depth & 1 != 0,
    }
}

fn verify_selection(cover: &Coverage<'_, 2>, rule: RegionCoverage, cancel: CancellationToken<'_>) -> Result<()> {
    require(!matches!(rule, AtLeast(0) | Exactly(0)))?;
    cover.verify_projection(|depth| match rule {
        AtLeast(k) => i128::from(depth) > k as i128 - 1,
        Exactly(k) => i128::from(depth) - k as i128 == 0,
        Odd => depth % 2 == 1,
    }, cancel)
}
