//! 由原分量的有序不相交性检查两处切口，直接构造两端精确交集。

use super::{FeasibleInterval, FeasibleParameters, FeasibleWindow, super::map::Path};
use crate::error::{rejected, require};
use core::{cmp::Ordering::{self, Equal, Greater, Less}, ops::Range};
use cosmos_foundation::Result;

/// @brief 原分量序与非空窗口已验，按切口两侧原端点独立检查全部相交分量的覆盖。
/// @pre 比较回调绑定本次位置域和独占字区。传入范围未受信。
/// @post 返回窗口借原集，单项同时受两界限制。假空、越界、遗漏或相交项为空均拒绝。
/// @complexity 至多四个相邻分量检查和两次区间相交，常数时间与空间。
pub(super) fn verify<'a, S: Path>(
    set: &'a FeasibleParameters<'a, S>, indices: Range<usize>,
    low: (S::Parameter,bool), high: (S::Parameter,bool),
    mut cmp: impl FnMut(S::Parameter, S::Parameter) -> Result<Ordering>,
) -> Result<FeasibleWindow<'a,S>> {
    let (a,b) = (indices.start, indices.end);
    require(a <= b && b <= set.len())?;
    let get = |i| set.get(i).ok_or_else(rejected);
    // 左侧被排除的分量恰好有 a 个。窗口左界沿正向越过原右端点时无交。
    for i in [a.checked_sub(1), (a < set.len()).then_some(a)].into_iter().flatten() {
        let item = get(i)?;
        let before = match cmp(low.0, item.upper())? {
            Greater => true,
            Equal => !low.1 || !item.includes_upper(),
            Less => false,
        };
        require(before == (i < a))?;
    }
    // 从 b 开始全在右侧。即使 a=b，也要分别证明两个半边排除了全部原分量。
    for i in [b.checked_sub(1), (b < set.len()).then_some(b)].into_iter().flatten() {
        let item = get(i)?;
        let after = match cmp(high.0, item.lower())? {
            Less => true,
            Equal => !high.1 || !item.includes_lower(),
            Greater => false,
        };
        require(after == (i >= b))?;
    }
    if a == b { return Ok(FeasibleWindow::empty(set)); }
    let first = intersect(get(a)?, low, high, &mut cmp)?;
    let last = if a == b-1 { first } else { intersect(get(b-1)?, low, high, &mut cmp)? };
    Ok(FeasibleWindow::from_verified(set, indices, first, last))
}

// 取更内侧的界，实值相等时两边都包含才闭合。该操作不会改变行程参数化。
fn intersect<P: Copy>(
    part: FeasibleInterval<P>, low: (P,bool), high: (P,bool),
    cmp: &mut impl FnMut(P,P) -> Result<Ordering>,
) -> Result<FeasibleInterval<P>> {
    let left = match cmp(low.0, part.lower())? {
        Greater => low,
        Equal => (part.lower(), low.1 && part.includes_lower()),
        Less => (part.lower(), part.includes_lower()),
    };
    let right = match cmp(high.0, part.upper())? {
        Less => high,
        Equal => (part.upper(), high.1 && part.includes_upper()),
        Greater => (part.upper(), part.includes_upper()),
    };
    let order = cmp(left.0, right.0)?;
    require(order == Less || order == Equal && left.1 && right.1)?;
    Ok(FeasibleInterval::clipped(left, right))
}
