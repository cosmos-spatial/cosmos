//! 在已验的原行程可行分量上搜索与非空窗口相交的连续下标区间。

use core::{cmp::Ordering::{self, Equal, Greater}, ops::Range};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};

/// @brief 只提交两处下标分界。端点对中的布尔量表示该端点是否包含。
/// @pre 原分量非空、极大、按参数递增；窗口自身非空。compare 取参数真实次序。
/// @post 范围为左闭右开，空交两处下标相同。读取、比较失败或取消直接退出。
/// @complexity R 个分量，两个 O(log(R+1)) 二分，常数额外存储，不改写原分量。
pub fn range<P: Copy>(
    count: usize, lower: (P, bool), upper: (P, bool),
    component: impl Fn(usize) -> Result<[(P,bool); 2]>,
    mut compare: impl FnMut(P,P) -> Result<Ordering>, cancel: CancellationToken<'_>,
) -> Result<Range<usize>> {
    // 首个可以到达窗口左界或其右侧的原分量。
    let start = partition(count, |i| {
        let (value, closed) = component(i)?[1];
        let order = compare(value, lower.0)?;
        Ok(order == Greater || order == Equal && closed && lower.1)
    }, cancel)?;
    // 首个完全在窗口右侧的原分量。等号时任一端开即相离。
    let end = partition(count, |i| {
        let (value, closed) = component(i)?[0];
        let order = compare(value, upper.0)?;
        Ok(order == Greater || order == Equal && !(closed && upper.1))
    }, cancel)?;
    Ok(start..end)
}

/// 在同一有序分量域上取首个满足单调条件的下标。全不满足时返回 count。
/// 调用方须独立核对分界两邻。只借用本次回调和取消令牌，O(log(count+1)) 时间。
pub fn partition(
    count: usize, mut at_or_after: impl FnMut(usize) -> Result<bool>, cancel: CancellationToken<'_>,
) -> Result<usize> {
    let (mut low, mut high) = (0, count);
    while low < high {
        if cancel.is_cancelled() { return Err(Error::new(ErrorCode::Cancelled)); }
        let mid = low + (high - low) / 2;
        if at_or_after(mid)? { high = mid; } else { low = mid + 1; }
    }
    Ok(low)
}
