use crate::{observe, require};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_pointset_checker::Point;
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use cosmos_triangulation::{NONE, orientation};

/// @brief 独立单调链检查凸包有向边，保留凸包上的原站点。
/// @pre 点为严格字典序，且不全共线。next 只含候选真外边，按材料在左编号。
/// @return 两条链之外没有别的边界；所有匹配边恰覆盖整个凸包。
pub(super) fn verify(next: &[u32], points: &[Point], ledger: &ResourceLedger, cancel: CancellationToken<'_>) -> Result<()> {
    let mut stack = BudgetedScratch::try_allocate_filled(ledger, points.len(), 0u32, cancel)?;
    let mut expected = 0;
    for reverse in [false, true] {
        let mut count = 0;
        for i in 0..points.len() {
            observe(cancel)?;
            let v = if reverse { points.len() - 1 - i } else { i };
            while count >= 2 {
                observe(cancel)?;
                let [a, b] = [stack.as_slice()[count - 2], stack.as_slice()[count - 1]];
                if orientation(points[a as usize], points[b as usize], points[v]) >= 0 { break; }
                count -= 1;
            }
            stack.as_mut_slice()[count] = v as u32;
            count += 1;
        }
        for edge in stack.as_slice()[..count].windows(2) {
            observe(cancel)?;
            require(next[edge[0] as usize] == edge[1])?;
            expected += 1;
        }
    }
    let mut actual = 0;
    for &v in next {
        observe(cancel)?;
        actual += usize::from(v != NONE);
    }
    require(expected == actual)
}
