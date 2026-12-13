//! 有理取样只提交两个相邻分数。检查侧由行列式、原端点和分母上限决定能否交付。

use core::cmp::Ordering::{self, Equal};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};

/// 正分母 a/b，0≤a≤b。只在当前单图的单位区间内搜索。
#[derive(Clone, Copy)]
pub struct Fraction {
    pub a: u64,
    pub b: u64,
}

fn invalid() -> Error { Error::new(ErrorCode::ContractMismatch) }

fn combine(base: Fraction, fixed: Fraction, k: u64) -> Result<Fraction> {
    // 两个 u64 的乘积再加一个 u64 仍可放入 u128。实际分母还受 M 限制。
    let sum = |x,y| u64::try_from(u128::from(x)+u128::from(y)*u128::from(k)).map_err(|_| invalid());
    Ok(Fraction { a:sum(base.a,fixed.a)?, b:sum(base.b,fixed.b)? })
}

/// @brief 提出夹住全部成员的左右分数。只在所有分母 1 的时刻都已排除后使用。
/// @pre limit 正，回调依原区间判定分数偏左、命中或偏右，严格遵守开闭关系。
/// @post 哨兵分母均不大于上限，行列式为 1。区间可含无理单点，未找到分数也返回证据。
/// @complexity O(log(limit+1)) 次比较，固定空间，取消或比较失败原样退出。
pub fn neighbors(
    limit: u64, mut classify: impl FnMut(Fraction) -> Result<Ordering>, cancel: CancellationToken<'_>,
) -> Result<[Fraction;2]> {
    if limit == 0 { return Err(invalid()); }
    let mut ends = [Fraction { a:0,b:1 }, Fraction { a:1,b:1 }];
    let mut evaluate = |x| {
        if cancel.is_cancelled() { return Err(Error::new(ErrorCode::Cancelled)); }
        classify(x)
    };
    while ends[0].b <= limit-ends[1].b {
        let direction = evaluate(combine(ends[0],ends[1],1)?)?;
        if direction == Equal { break; }
        let i = usize::from(direction == Ordering::Greater);
        let (base,fixed) = (ends[i],ends[1-i]);
        let max = (limit-base.b)/fixed.b;
        // (base+k·fixed) 随 k 严格移向另一侧。k=1 已在当前侧。
        let still_outside = |k| Ok(evaluate(combine(base,fixed,k)?)? == direction);
        let k = jump(max,still_outside)?;
        ends[i] = combine(base,fixed,k)?;
    }
    Ok(ends)
}

/// 取最大仍在同侧且分母合法的系数。先倍增，再在最后一跳二分，不构造 max+1。
/// 后继跳跃必须换侧，分母和每次至少增至原来的 √(k+1) 倍。
fn jump(max: u64, mut outside: impl FnMut(u64) -> Result<bool>) -> Result<u64> {
    let mut lo = 1u64;
    while lo < max {
        let mut hi = lo.checked_mul(2).map_or(max,|v| v.min(max));
        if outside(hi)? {
            lo = hi;
            continue;
        }
        while hi-lo > 1 {
            let mid = lo+(hi-lo)/2;
            if outside(mid)? { lo = mid; } else { hi = mid; }
        }
        break;
    }
    Ok(lo)
}
