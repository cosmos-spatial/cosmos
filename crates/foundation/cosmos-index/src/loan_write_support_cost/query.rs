use crate::u64_cost::{leaves, loan};
use super::U64LoanWriteSupportCosts;

/// 只从 LoanCosts 唯一公式投影四条既有链；整体未知仍为 None。
pub(super) const fn project(costs: Option<loan::LoanCosts>) -> Option<U64LoanWriteSupportCosts> {
    let costs = match costs { Some(costs) => costs, None => return None };
    Some(U64LoanWriteSupportCosts {
        capacity: costs.capacity,
        truncate: costs.truncate,
        fill_to: costs.fill,
        as_mut_slice: costs.mut_slice,
    })
}

/// 查询具名 u64 Loan 写支持成本；复用完整 LoanCosts，不复制任何链公式。
///
/// 上游任一尺寸、整体子项或受检运算失败均 None，未选中项失败也不忽略。
/// 消费者须在 const 中合成最终费用，运行期只读常量；该 const fn 可被
/// 运行期调用，但求值辅助帧不在字段报价内。时间/辅助空间 O(1)，无分配、
/// 回调、unsafe 或共享写入；整数精确，不授予 Loan 或任何准入资格。
pub const fn u64_loan_write_support_costs() -> Option<U64LoanWriteSupportCosts> {
    let _leaf = match leaves::compute() { Some(leaf) => leaf, None => return None };
    project(loan::compute::<u64>())
}
