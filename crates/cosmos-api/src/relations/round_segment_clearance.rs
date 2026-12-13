use crate::{CancellationToken, Result};
use core::mem::size_of;

pub use cosmos_region_boundary::round_segment_clearance::{RoundSegment, compare_round_segment_clearance};
pub use cosmos_region_boundary_checker::{
    RoundSegmentClearance, RoundSegmentClearanceCost, RoundSegmentClearanceKind, RoundSegmentClearances,
};

/// 列出两批圆端直段中净距小于或等于阈值的全部来源对。
pub fn round_segment_clearances(
    left: &[RoundSegment], right: &[RoundSegment], threshold_nm: u32,
) -> Result<RoundSegmentClearances> {
    round_segment_clearances_with_cancel(left, right, threshold_nm, CancellationToken::empty())
}

/// @brief 可取消的两批闭圆端直段净距查询，结果自持。
/// @pre 两侧中心段属于同一 P0 坐标系。直径和阈值以整纳米表示。
/// @post 命中保留从零开始的左右原序号。输入切片可重叠，来源按角色独立参与。
/// 零直径为空，正直径零长段为闭盘。阈值为零时接触和重叠均返回等于。
/// @complexity N 个输入、B 个异组闭盒对、K 个命中，时间 O((N+B) log(N+1))，存储 O(N+K)。
/// @thread_safety 调用独占账目与暂存。资源失败或观察到取消时回收一切未发布载荷。
pub fn round_segment_clearances_with_cancel(
    left: &[RoundSegment], right: &[RoundSegment], threshold_nm: u32, cancel: CancellationToken<'_>,
) -> Result<RoundSegmentClearances> {
    let control = size_of::<(
        [[&[RoundSegment]; 2]; 3], [u32; 3], [CancellationToken<'_>; 3], [Result<RoundSegmentClearances>; 3],
    )>() as u64;
    // 输入借用仅统计两切片的并集。此处另计令牌指向的外部状态，令牌值已在上方计入。
    let control = control.checked_add(cancel.borrowed_state_bytes() as u64)
        .ok_or_else(|| crate::Error::new(crate::ErrorCode::RepresentationCapacityExceeded))?;
    cosmos_region_boundary_checker::publish_round_segment_clearances([left, right], threshold_nm, cancel, control)
}
