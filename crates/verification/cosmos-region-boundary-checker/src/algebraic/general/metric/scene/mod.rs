//! 已发布闭材料的静态场景。一个同账调用产生自持、可按业务标识追溯的关系报告。
mod evaluate;
mod image;
mod plan;
mod publish;
mod report;
#[cfg(test)]
mod tests;

pub use cosmos_region_boundary::scene::{SceneRequirement, SceneRule};
pub use report::{ScenePair, SceneReport};

use super::{AlgebraicDistanceSource as Source, arena::word};
use crate::algebraic::general::{WORKING_SET_LIMIT, boolean::{PublishedRegionRef as Input, batch::budget, relation}, buffer::Buffer};
use crate::error::{capacity_error, observe, observe_at, require};
use core::mem::{size_of, size_of_val};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, ErrorStage, Result};
use cosmos_memory::{Building, Frozen};
use cosmos_runtime::{BudgetedBuffer, BudgetedScratch, PreparedResult, ResourceLedger};

type Object<'a> = (u64, Input<'a>);

fn error() -> Error { Error::new(ErrorCode::ContractMismatch) }

fn account<'a>(
    input: impl ExactSizeIterator<Item = Object<'a>> + Clone, rules: &[SceneRule], input_bytes: u64,
    outer: u64, limit: u64, cancel: CancellationToken<'_>,
) -> Result<ResourceLedger> {
    word(input.len())?;
    word(rules.len())?;
    let local = size_of::<(
        [BudgetedScratch<'_, Object<'_>>; 4], [Buffer<'_, evaluate::Row>; 5],
        [Buffer<'_, u32>; 8], [evaluate::Table<'_>; 4], [evaluate::Row; 12],
        [image::Image<'_>; 6], [ScenePair<'_>; 6], [SceneRule; 16], [Object<'_>; 12],
        [BudgetedBuffer<'_, u32, Building>; 4], [BudgetedBuffer<'_, u32, Frozen>; 5],
        [Result<Option<PreparedResult<'_, u32>>>; 10], [Result<SceneReport>; 6],
        [usize; 180], [CancellationToken<'_>; 14], [u64; 32], [u32; 100],
    )>() as u64;
    let fixed = [local, plan::controls(), relation::extra_control(), super::arithmetic_control()]
        .into_iter().try_fold(outer, |a, b| a.checked_add(b).ok_or_else(capacity_error))?;
    let borrowed = input_bytes.checked_add(size_of_val(rules) as u64).ok_or_else(capacity_error)?;
    budget::budget(input.map(|(_, item)| item), cancel, borrowed, fixed, limit)
}

/// @brief 接受同一不可变切片的稳定投影，按实际区域物理并集准入。
/// @pre 每次迭代身份与输入一致，input_bytes 为源表实际借用，outer 计上层其他存储。
/// @post 数据和临时点对均在本次账中冻结与检查，退出前释放暂存，失败无前缀。
/// @complexity 按实际筛出的候选、规则适用次数、排列规模和位长计，详见门面合同。
/// @thread_safety 同步只读，不保留迭代器或活动引用。
pub fn query<'a>(
    inputs: impl ExactSizeIterator<Item = Object<'a>> + Clone, rules: &[SceneRule], radius_nm: u64,
    cancel: CancellationToken<'_>, input_bytes: u64, outer: u64,
) -> Result<SceneReport> {
    observe_at(cancel, ErrorStage::InputValidation)?;
    let ledger = account(inputs.clone(), rules, input_bytes, outer, WORKING_SET_LIMIT, cancel)?;
    execute(inputs, rules, radius_nm, &ledger, cancel, || {})
}

fn execute<'a>(
    inputs: impl ExactSizeIterator<Item = Object<'a>>, rules: &[SceneRule], radius: u64,
    ledger: &ResourceLedger, cancel: CancellationToken<'_>, before_commit: impl FnOnce(),
) -> Result<SceneReport> {
    let result = prepare(inputs, rules, radius, ledger, cancel).and_then(|pending| {
        before_commit();
        observe_at(cancel, ErrorStage::Commit)?;
        pending.finish_for_return().map(SceneReport).map_err(|(e, _)| e)
    });
    if result.is_err() { ledger.seal()?; }
    result
}

fn prepare<'l, 'a>(
    inputs: impl ExactSizeIterator<Item = Object<'a>>, rules: &[SceneRule], radius: u64,
    ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<PreparedResult<'l, u32>> {
    let n = inputs.len();
    let mut items = BudgetedScratch::try_allocate(ledger, n)?;
    for item in inputs {
        observe(cancel)?;
        items.push(item)?;
    }
    let items = items.as_slice();
    require(items.len() == n)?;
    let plan = plan::build(items, rules, radius, ledger, cancel)?;
    let candidates = plan.candidates;
    let table = evaluate::evaluate(items, rules, radius, &plan, ledger, cancel)?;
    drop(plan);
    publish::freeze(items, rules, radius, candidates, &table, ledger, cancel)
}
