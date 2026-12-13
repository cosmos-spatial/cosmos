//! 复合路径上对闭包取最小距离，只冻结可行且达到该值的线性单元。

use super::feasible::{capacity_error, freeze_runs, observe, rejected};
use core::cmp::Ordering::{self, Equal, Less};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_memory::Frozen;
use cosmos_runtime::{BudgetedBuffer, BudgetedScratch, ResourceLedger};

/// 闭包上的一次取值。常值开段借用紧邻左切点的值，不将该端点变为可选。
pub struct RouteTrial<P> {
    pub point: P,
    pub feasible: bool,
    pub constant_open: bool,
}

/// @brief 保留所有获胜的真单元，同时给出一个下确界见证单元号。
/// @pre 切点与开段交替。常值开段的左切点已参与比较，不能缺席。非空域至少有一项。
/// @post 等距时优先首个可选切点或内部单点，其余取最早闭包边界。见证可以不在真段中。
/// @complexity C 个单元，O(C) 次取值和比较、O(C) 字节标志。独占账目暂存，无跨调用状态。
pub fn optimal_route_runs<'l, P: Copy>(
    cells: usize, mut trial: impl FnMut(usize) -> Result<Option<RouteTrial<P>>>,
    mut compare: impl FnMut(P, P) -> Result<Ordering>, ledger: &'l ResourceLedger,
    cancel: CancellationToken<'_>,
) -> Result<(usize, BudgetedBuffer<'l, u64, Frozen>)> {
    let mut flags = BudgetedScratch::try_allocate_filled(ledger, cells, 0u8, cancel)?;
    let mut best = None;
    let mut first = 0;
    let mut selected = false;
    for (i, mark) in flags.as_mut_slice().iter_mut().enumerate() {
        observe(cancel)?;
        let Some(item) = trial(i)? else { continue; };
        let order = match best {
            Some((_, point)) => compare(item.point, point)?,
            None => Less,
        };
        let available = item.feasible && !item.constant_open;
        if order == Less {
            // 不反复清空已扫前缀。最后一次严格改进之前的等距位全部作废。
            first = i;
            best = Some((i, item.point));
            selected = available;
        } else if order == Equal && available && !selected {
            best = Some((i, item.point));
            selected = true;
        }
        *mark = u8::from(item.feasible && (order == Less || order == Equal));
    }
    let (witness, _) = best.ok_or_else(rejected)?;
    let mut runs = 0u64;
    let mut prior = 0;
    for (i, flag) in flags.as_mut_slice().iter_mut().enumerate() {
        observe(cancel)?;
        if i < first { *flag = 0; }
        if *flag > prior { runs = runs.checked_add(1).ok_or_else(capacity_error)?; }
        prior = *flag;
    }
    Ok((witness, freeze_runs(flags, runs, ledger, cancel)?))
}
