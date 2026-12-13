//! 将已核验的点到各片支撑的获胜原号投到有序路径单元。
//! 只写候选，末端粘合和每片完整原像由签发侧单独检查。

use super::feasible::{capacity_error, freeze_runs, observe, rejected, require};
use crate::{ClearanceFootKind, ClearanceSupport, clearance_nearest::decode};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_memory::Frozen;
use cosmos_pointset::Point;
use cosmos_runtime::{BudgetedBuffer, BudgetedScratch, ResourceLedger};

fn at_anchor(support: ClearanceSupport, reference: Point) -> bool {
    let ClearanceSupport::Circle { center, through } = support else { return false; };
    let x = i128::from(through.x()) - i128::from(center.x());
    let y = i128::from(through.y()) - i128::from(center.y());
    let a = i128::from(reference.x()) - i128::from(center.x());
    let b = i128::from(reference.y()) - i128::from(center.y());
    x * b == y * a && x * a + y * b > 0
}

/// @brief 获胜片的两个端点占偶数位。相邻端点间的奇数位代表整片内部或唯一内部足点。
/// @pre 目标表与原片同序，点目标仅表停驻。闭环共享编号 0。整周的 through 为锚点。
/// @post 只冻结线性极大真段，不按空间坐标合并不同经过。
/// @complexity N 片、W 个获胜片。O(N+W) 时间和 O(N) 暂存，单调用独占。
pub fn nearest_route_runs<'l>(
    targets: &[ClearanceSupport], reference: Point, winners: &[u64], periodic: bool,
    ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<BudgetedBuffer<'l, u64, Frozen>> {
    use ClearanceFootKind::*;
    let end = targets.len().checked_mul(2).ok_or_else(capacity_error)?;
    let cells = end.checked_add(usize::from(!periodic)).ok_or_else(capacity_error)?;
    let mut flags = BudgetedScratch::try_allocate_filled(ledger, cells, 0u8, cancel)?;
    for &word in winners {
        observe(cancel)?;
        let (id, kind) = decode(word).ok_or_else(rejected)?;
        let target = *targets.get(id as usize).ok_or_else(rejected)?;
        let base = (id as usize).checked_mul(2).ok_or_else(capacity_error)?;
        let marks = match kind {
            Point | WholeSupport => 0b111,
            Start => 0b001,
            End => 0b100,
            BothEndpoints => 0b101,
            Radial if at_anchor(target, reference) => 0b101,
            SegmentInterior | Radial => 0b010,
        };
        // 同一接头可能被前后两片标记，候选只记一次。
        for j in 0..3 {
            if marks & (1 << j) == 0 { continue; }
            let cell = base + j;
            let index = if periodic && cell == end { 0 } else { cell };
            *flags.as_mut_slice().get_mut(index).ok_or_else(rejected)? = 1;
        }
    }
    let mut runs = 0u64;
    let mut prev = 0;
    for &bit in flags.as_slice() {
        observe(cancel)?;
        if bit > prev { runs = runs.checked_add(1).ok_or_else(capacity_error)?; }
        prev = bit;
    }
    require(runs > 0)?;
    freeze_runs(flags, runs, ledger, cancel)
}
