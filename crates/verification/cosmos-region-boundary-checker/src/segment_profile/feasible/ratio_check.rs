//! 以两侧排除和行列式核验最小分母，不复现生成端跳跃过程。

use super::{FeasibleInterval, ratio::Ratio};
use crate::error::{rejected, require};
use core::cmp::Ordering::{self, Equal, Greater, Less};
use cosmos_foundation::Result;
use cosmos_region_boundary::clearance_ratio::Fraction;

/// @brief 检查同一扩展单位图的两个哨兵，构造唯一可能的最小分母样点。
/// @pre 分母 1 已全部排除。比较按同一已验区间解释，允许哨兵位于被排除的开端。
/// @post b+d 超限时证无合格分数。否则中间分数仍须实际命中。错误证据一律拒绝。
/// @complexity 常数次端点实值比较，整数用 u128 交叉乘。无动态申请或跨调用状态。
pub(super) fn verify<P: Ratio>(
    run: FeasibleInterval<P>, limit: u64, [left,right]: [Fraction;2],
    mut compare: impl FnMut(P,P) -> Result<Ordering>,
) -> Result<Option<P>> {
    for f in [left,right] { require(f.a <= f.b && (1..=limit).contains(&f.b))?; }
    let [a,b,c,d] = [left.a,left.b,right.a,right.b].map(u128::from);
    require((b*c).checked_sub(a*d) == Some(1))?;
    let chart = run.upper().chart();
    let lo = compare(P::ratio(chart,left)?,run.lower())?;
    let hi = compare(P::ratio(chart,right)?,run.upper())?;
    require(lo == Less || lo == Equal && !run.includes_lower())?;
    require(hi == Greater || hi == Equal && !run.includes_upper())?;

    // a/b < p/q < c/d 时 q = d(pb−qa)+b(qc−pd) ≥ b+d。等号唯一给出中间分数。
    if b+d > u128::from(limit) { return Ok(None); }
    let f = Fraction {
        a:u64::try_from(a+c).map_err(|_| rejected())?,
        b:u64::try_from(b+d).map_err(|_| rejected())?,
    };
    let sample = P::ratio(chart,f)?;
    let low = compare(run.lower(),sample)?;
    let high = compare(run.upper(),sample)?;
    require(low == Less || low == Equal && run.includes_lower())?;
    require(high == Greater || high == Equal && run.includes_upper())?;
    Ok(Some(sample))
}
