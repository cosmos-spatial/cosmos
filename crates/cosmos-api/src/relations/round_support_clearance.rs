use crate::{CancellationToken, Result, RoundSupport};
use core::mem::size_of;
pub use cosmos_region_boundary_checker::{RoundSupportClearance, RoundSupportClearances};

/// 列出两批独立图元之间所有材料净距小于或等于下限的跨侧来源对。
pub fn round_support_clearances(
    left: &[RoundSupport], right: &[RoundSupport], threshold_nm: u64,
) -> Result<RoundSupportClearances> {
    round_support_clearances_with_cancel(left, right, threshold_nm, CancellationToken::empty())
}

/// @brief 每个点、直段、圆弧或整圆周按自身直径加宽，奇数直径保留半纳米半径。
/// @pre 两批同坐标系且各自长度适合 u32。直径和下限以整纳米给出。空材料仍须使用合法支撑。
/// @post 命中编号分别相对于左右输入。重复出现和重叠切片各自保留，行顺序不作保证。
/// 零直径不参与，零下限的接触和交叠都为 Equal。支撑错误下标按先左后右拼接，失败无部分值。
/// @complexity N 为两批总长、B 为闭盒对数、K 为命中数。O((N+B) log(N+1)) 时间，
/// O(N+K) 暂存与结果，加固定数值区。B 和 K 均可能达到左右数量之积。
/// @thread_safety 同步只读，工作区独占，冻结结果可脱离输入使用。
pub fn round_support_clearances_with_cancel(
    left: &[RoundSupport], right: &[RoundSupport], threshold_nm: u64, cancel: CancellationToken<'_>,
) -> Result<RoundSupportClearances> {
    let outer = size_of::<(
        [[&[RoundSupport]; 2]; 3], [u64; 3], [CancellationToken<'_>; 3], [Result<RoundSupportClearances>; 3],
    )>() as u64;
    cosmos_region_boundary_checker::publish_round_support_clearances([left, right], threshold_nm, cancel, outer)
}
