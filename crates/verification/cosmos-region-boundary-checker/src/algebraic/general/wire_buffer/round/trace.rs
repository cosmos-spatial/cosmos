//! 沿已核的规范游程绑定真实外露原子的来源。仅在调用方选择追溯时构造目录。
mod boolean;
pub use boolean::{PublishedRoundBooleanTrace, RoundBooleanSpan, RoundBoundarySources, trace_round_batches_boolean};
mod directory;
mod encode;
mod verify;
#[cfg(test)]
mod tests;

pub use directory::{PublishedRoundUnionTrace, RoundBoundarySpan};
use super::{CancellationToken, Geometry, PublishedAlgebraicRegion, ResourceLedger, Result, RoundSupport,
    WORKING_SET_LIMIT, bound_blocks, round_counts, validate_sizes};
use crate::algebraic::general::{
    buffer::{Buffer, filled}, erosion, events::Arrangement, generate::Fragments,
    topology::{Boundary, Runs}, with_prepared_boundary,
};
use crate::error::{cancel_at, capacity_error, observe, rejected, require};
use core::mem::size_of;
use cosmos_foundation::ErrorStage;
use cosmos_runtime::{BudgetedScratch, PreparedResult};
use crate::algebraic::general::boundary_trace::{self, Pending, directory_control, finish, trace_control};

/// @brief 并集规范边上的真实正长经过。重复原号按出现区分，孤立端点不提供本段来源。
/// @pre 统一坐标系。逐项校验 P0 支撑，零宽保留原号但不盖料。outer 计入门面控制。
/// @post 同次交付权威区域、对应的来源目录和必要切点。失败、取消均无部分交付。
/// @complexity 除解析并集外按实际顶点、原子和经过线性处理，外露经过排序 O(S log(S+1))。
/// @thread_safety 仅调用期借用输入，返回结果不再依赖原始切片或调用工作区。
pub fn trace_published_round_union(
    input: &[RoundSupport], cancel: CancellationToken<'_>, outer: u64,
) -> Result<PublishedRoundUnionTrace> {
    validate_sizes([input.len(),0], cancel)?;
    let ledger = budget(input, cancel, outer, WORKING_SET_LIMIT)?;
    execute(input, cancel, &ledger, || {})
}

fn budget(
    input: &[RoundSupport], cancel: CancellationToken<'_>, outer: u64, limit: u64,
) -> Result<ResourceLedger> {
    super::budget(input, cancel, trace_control(outer)?, limit)
}

fn execute(
    input: &[RoundSupport], cancel: CancellationToken<'_>, ledger: &ResourceLedger,
    before_commit: impl FnOnce(),
) -> Result<PublishedRoundUnionTrace> {
    finish(prepare(input, cancel, ledger),cancel,ledger,before_commit).map(PublishedRoundUnionTrace)
}

fn prepare<'l>(
    input: &[RoundSupport], cancel: CancellationToken<'_>, ledger: &'l ResourceLedger,
) -> Result<Option<Pending<'l>>> {
    let [count,_] = round_counts([input,&[]],cancel)?;
    if count == 0 { return Ok(None); }
    let construct = cancel_at(ErrorStage::CandidateConstruction);
    let mut g = Geometry::new(ledger,cancel).map_err(construct)?;
    let f = bound_blocks(&mut g, [input,&[]], count, ledger)?;
    with_prepared_boundary(&mut g, &f, ledger, cancel, |g,a,b,runs,region| {
        let (index, selected) = encode::prepare(a,b,runs,&f,None,ledger,cancel).map_err(construct)?;
        let knots = erosion::prepare_points(g,a,selected.as_slice(),ledger).map_err(construct)?;
        Ok(Some(Pending { region,index,knots }))
    })
}
