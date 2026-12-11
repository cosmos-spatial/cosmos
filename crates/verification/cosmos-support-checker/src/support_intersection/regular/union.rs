use super::{WORKING_SET_LIMIT, borrowed_bytes, control, run_publication};
use crate::{PublishedSupport, error::{observe, overflow}, support_intersection::input::with_bound_open_fragments, raw_publish::prepare_contour_support};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_runtime::ResourceLedger;

/// @brief 求两份已发布支撑的一维正则化并集。
/// @param a 第一操作数。其规范边依原边号占据本次来源的前段。
/// @param b 第二操作数。其规范边依原边号紧随第一操作数的来源。
/// @param cancel 同步调用的取消信号。空 token 表示恒不取消。
/// @pre 两输入使用相同坐标系、单位和平面方向，在调用内只读。允许为空或借用同一对象。
/// @return 任一输入覆盖的非零闭线段与解析闭圆弧所成的自持规范支撑。表示容量、预算、
/// 实际分配、候选拒绝及取消保持各自错误类别。
/// @post 重叠曲段共享几何，异载体交点和切点保留共同节点，完整圆周按既有整圆规范形表达。
/// 每条输入规范边形成一条开放单片段来源，别名输入仍保留两个角色。结果可离开输入继续运算。
/// @complexity N 为两输入规范边数之和，L 为最大有理分量位长。精确重借及来源绑定需
/// O(N L³) 时间、O(N) 描述槽及 O(L) 位临时幅值。设 K 为本批实际闭盒候选对数，
/// 完整事件、规范化和独立冻结核对关于 N、K 和输出规模的复杂度沿用 [`crate::publish_raw_support`]。
/// @note 有理载体、二次端点与解析弧向按原精确值重借，不作网格转换。
/// @thread_safety 输入允许并发只读。调用独占一份 16 GiB 账目，输入别名的借用只计一次，
/// 几何暂存归还后、移交前观察取消。
pub fn union_published_supports(
    a: &PublishedSupport,
    b: &PublishedSupport,
    cancel: CancellationToken<'_>,
) -> Result<PublishedSupport> {
    apply(a, b, cancel, 0)
}

pub(super) fn apply(
    a: &PublishedSupport, b: &PublishedSupport, cancel: CancellationToken<'_>, outer_control: u64,
) -> Result<PublishedSupport> {
    observe(cancel)?;
    let fixed = control::union_control_bytes()?.checked_add(outer_control).ok_or_else(overflow)?;
    let ledger = ResourceLedger::new(
        borrowed_bytes(a, b)?, fixed, WORKING_SET_LIMIT, WORKING_SET_LIMIT,
    )?;
    run([a, b], &ledger, cancel, || {})
}

fn run(
    inputs: [&PublishedSupport; 2],
    ledger: &ResourceLedger,
    cancel: CancellationToken<'_>,
    before_commit: impl FnOnce(),
) -> Result<PublishedSupport> {
    run_publication(ledger, cancel, || {
        // 直接按两份冻结结果的边号重借。即使地址相同，也为每个操作数保留一份来源角色。
        with_bound_open_fragments(inputs, ledger, cancel, |source| {
            let contours = source.contours();
            prepare_contour_support(contours, contours.len(), source.bits(), ledger, cancel, |original| {
                source.verify(inputs, original, cancel)
            })
        })
    }, before_commit)
}

#[cfg(test)]
mod tests;
