use super::{aggregate,inputs,U8BitmapCheckSupportCosts};

/// 查询具名u8位图检查的六组低层链费用，不复制原已批准的计算式。
///
/// 任一整体Loan/Bitmap、尺寸或受检算术失败均None，未选中项失败也不忽略。
/// 消费者须在const/inline const中组成完整费用，运行期仅读常量；该const fn
/// 也允许运行期调用，此时求值辅助帧不在字段报价内。固定项数下时间和
/// 辅助空间O(1)，无分配、回调、unsafe、借用逃逸或共享写；整数精确。
/// 返回值不授予位图、Ready、Owner、资源准入或独立Checker资格。
pub const fn u8_bitmap_check_support_costs() -> Option<U8BitmapCheckSupportCosts> {
    aggregate::compute(take_cost!(inputs::compute()))
}
