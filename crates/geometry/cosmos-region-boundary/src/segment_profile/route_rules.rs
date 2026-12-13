//! 逐目标的净距下限。只改变规则求解中的私有标签，原几何比较仍由原图保留。

use super::{ClearanceRule, feasible::{capacity_error, freeze_runs, observe, require}};
use core::cmp::Ordering::{self, Equal, Less};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_memory::Frozen;
use cosmos_runtime::{BudgetedBuffer, BudgetedScratch, ResourceLedger};

/// 私有归并标签非负即通过，正值仍表示严格大于。严格目标的等号只能进入失败类。
pub fn qualify(value: Ordering, rule: ClearanceRule) -> Ordering {
    match (value, rule) {
        (Equal, ClearanceRule::StrictlyGreater) => Less,
        _ => value,
    }
}

/// @brief 将各片已归并的规则标签冻结为线性真段，接头以出发片为主。
/// @pre 每片按原参数递增，末行无后继。首尾在周期域只保留第一个出发位置。
/// @post 使用原图的单元号，切点和开段各占一位。失败时不保留部分段。
/// @complexity M 个局部行，O(M) 时间及受控暂存。调用独占，冻结后交由检查侧逐行核对。
pub fn qualified_route_runs<'l>(
    rows: usize, cells: usize, periodic: bool,
    mut read: impl FnMut(usize) -> Result<(Ordering, Option<Ordering>)>,
    ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<BudgetedBuffer<'l, u64, Frozen>> {
    let mut marks = BudgetedScratch::try_allocate(ledger, cells)?;
    let mut runs = 0u64;
    let mut prior = false;
    let mut emit = |value| {
        let allowed = value != Less;
        if allowed && !prior { runs = runs.checked_add(1).ok_or_else(capacity_error)?; }
        prior = allowed;
        marks.push(u8::from(allowed))
    };
    for j in 0..rows {
        observe(cancel)?;
        let (at, after) = read(j)?;
        if let Some(next) = after {
            emit(at)?;
            emit(next)?;
        } else if !periodic && j + 1 == rows {
            emit(at)?;
        }
    }
    require(marks.as_slice().len() == cells)?;
    freeze_runs(marks, runs, ledger, cancel)
}
