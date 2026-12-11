use super::{SupportBooleanOperation, input::{with_bound_open_fragments, with_fragments, with_open_fragments}, query::{WORKING_SET_LIMIT, borrowed_bytes}};
use crate::{
    PublishedSupport,
    error::{observe, overflow},
    publish::{PreparedSupport, is_clean_entry},
    raw_publish::prepare_contour_support,
};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_intersection::{ContourInput, PrimitiveFragment};
use cosmos_runtime::ResourceLedger;
use core::ptr;
use operation::Operation;

mod control;
mod coverage;
mod difference;
mod operation;
mod select;
mod union;

pub use union::union_published_supports;

/// @brief 求两份已发布支撑的一维正则化交集。
/// @pre 两输入使用相同坐标系、单位和平面方向，在调用内只读。允许为空或借用同一对象。
/// @return 两输入公共非零闭线段和解析闭圆弧所成的自持规范支撑。精确容量、预算、
/// 实际分配、候选拒绝和取消错误按原类别返回。
/// @post 孤立交点被舍弃，公共曲段包含端点。每个派生片段形成一个开放单片段来源，
/// 序号只用于解释本次结果。结果可脱离两输入继续读取和精确求交。
/// @complexity N 为两输入规范边数的和，K 为跨输入闭盒候选数，M 为派生片段数，
/// L 为最大有理分量位长。提取和覆盖检查需 O((N log(N+1) + K)L³ + K log(N+1)) 时间，
/// O(N) 槽和 O(L) 位幅值，M≤N。派生批的规范化和冻结检查沿用 [`crate::publish_raw_support`]。
/// @note 有理载体与二次端点沿用精确输入，不作网格转换。同圆两弧的非零公共分量全部保留。
/// @thread_safety 输入允许并发只读。整次调用独占 16 GiB 账目和暂存，暂存释放后观察取消。
pub fn intersect_published_supports(
    a: &PublishedSupport,
    b: &PublishedSupport,
    cancel: CancellationToken<'_>,
) -> Result<PublishedSupport> {
    apply(Operation::Intersection, a, b, cancel, 0)
}

/// @brief 求两份已发布支撑的有序一维正则化差集 A 减 B。
/// @pre 两输入使用相同坐标系、单位和平面方向，在调用内只读。
/// @return A 覆盖且 B 未覆盖的开曲段的闭包并，采用自持规范支撑。精确容量、预算、
/// 实际分配、候选拒绝和取消错误按原类别返回。
/// @post 切口端点属于结果，单点接触保留 A 的局部曲线。每个保留片段是本次结果的
/// 一个开放单片段来源，原轮廓与方向由对应输入解释。结果可脱离两输入继续精确运算。
/// @complexity N 为两输入规范边数的和，K 为异侧闭盒候选数，L 为最大有理分量位长。
/// 构造和覆盖检查需 O((N log(N+1) + K)L³ + K log(N+1)) 时间、O(N) 槽和 O(L) 位
/// 幅值。派生批的规范化和冻结检查沿用 [`crate::publish_raw_support`]。
/// @note 空 A、别名或完整覆盖返回空。空 B 仍建立新来源。全程沿用精确有理载体和
/// 二次端点。圆边按自身真实起点的逆时针序扣除，整圆由原规范边表示。
/// @thread_safety 输入允许并发只读。调用独占 16 GiB 账目，暂存归还后、提交前观察取消。
pub fn subtract_published_supports(
    a: &PublishedSupport,
    b: &PublishedSupport,
    cancel: CancellationToken<'_>,
) -> Result<PublishedSupport> {
    apply(Operation::Difference, a, b, cancel, 0)
}

/// @brief 求两份精确支撑的一维正则化对称差。
/// @pre 两输入使用相同坐标系、单位和平面方向，在调用内只读。
/// @post 返回只由单侧覆盖的开线段和开圆弧的闭包。点接触不产生扣段。每个
/// 保留片段形成当前调用的一个开放单片段来源。可脱离输入继续运算。
/// @complexity 沿用 [`subtract_published_supports`]，在一次异侧闭盒扫描中登记两侧。
/// @thread_safety 调用独占账目及暂存。归还暂存后观察取消，再移交结果。
pub fn symmetric_difference_published_supports(
    a: &PublishedSupport,
    b: &PublishedSupport,
    cancel: CancellationToken<'_>,
) -> Result<PublishedSupport> {
    apply(Operation::SymmetricDifference, a, b, cancel, 0)
}

/// 计入上层控制后派发到对应的一维正则运算。整个调用共用一份几何账目。
pub fn boolean_published_supports_with_outer_control(
    a: &PublishedSupport, b: &PublishedSupport, operation: SupportBooleanOperation,
    cancel: CancellationToken<'_>, outer_control: u64,
) -> Result<PublishedSupport> {
    let operation = match operation {
        SupportBooleanOperation::Union => return union::apply(a, b, cancel, outer_control),
        SupportBooleanOperation::Intersection => Operation::Intersection,
        SupportBooleanOperation::Difference => Operation::Difference,
        SupportBooleanOperation::SymmetricDifference => Operation::SymmetricDifference,
    };
    apply(operation, a, b, cancel, outer_control)
}

fn apply(
    operation: Operation,
    a: &PublishedSupport,
    b: &PublishedSupport,
    cancel: CancellationToken<'_>,
    outer_control: u64,
) -> Result<PublishedSupport> {
    observe(cancel)?;
    let fixed = control::control_bytes(operation)?.checked_add(outer_control).ok_or_else(overflow)?;
    let ledger = ResourceLedger::new(
        borrowed_bytes(a, b)?, fixed, WORKING_SET_LIMIT, WORKING_SET_LIMIT,
    )?;
    run(operation, [a, b], &ledger, cancel, || {})
}

fn run(
    operation: Operation,
    inputs: [&PublishedSupport; 2],
    ledger: &ResourceLedger,
    cancel: CancellationToken<'_>,
    before_commit: impl FnOnce(),
) -> Result<PublishedSupport> {
    run_publication(ledger, cancel, || prepare(operation, inputs, ledger, cancel), before_commit)
}

/// 同一调用的暂存归还后才可提交冻结载荷。失败在归还待发布载荷后封账。
fn run_publication<'l>(
    ledger: &'l ResourceLedger,
    cancel: CancellationToken<'_>,
    prepare: impl FnOnce() -> Result<PreparedSupport<'l>>,
    before_commit: impl FnOnce(),
) -> Result<PublishedSupport> {
    if !is_clean_entry(ledger) {
        observe(cancel)?;
        return Err(Error::new(ErrorCode::InternalInvariantViolation));
    }
    let result = prepare().and_then(|prepared| {
        before_commit();
        prepared.finish(cancel)
    });
    if result.is_err() {
        ledger.seal()?;
    }
    result
}

fn prepare<'l>(
    operation: Operation,
    inputs: [&PublishedSupport; 2],
    ledger: &'l ResourceLedger,
    cancel: CancellationToken<'_>,
) -> Result<PreparedSupport<'l>> {
    observe(cancel)?;
    let [first, second] = inputs;
    let same_input = ptr::eq(first, second);
    let (first_empty, second_empty) = (first.edge_count() == 0, second.edge_count() == 0);
    let (empty_result, reuse) = match operation {
        Operation::Intersection => (first_empty || second_empty, same_input.then_some(first)),
        Operation::Difference => (first_empty || same_input, second_empty.then_some(first)),
        Operation::SymmetricDifference => (same_input || (first_empty && second_empty),
            if first_empty { Some(second) } else { second_empty.then_some(first) }),
    };
    // 已发布空支撑和指针别名可直接适用集合恒等式。
    if empty_result {
        return prepare_selected(&[], [1, 1], ledger, cancel, |_| Ok(()));
    }
    if let Some(input) = reuse {
        // 集合恒等式选定输入角色，其完整投影和同一原切片绑定本次派生来源。
        return with_bound_open_fragments([input], ledger, cancel, |source| {
            let contours = source.contours();
            prepare_contour_support(contours, contours.len(), source.bits(), ledger, cancel, |original| {
                source.verify([input], original, cancel)
            })
        });
    }
    with_fragments(&inputs, ledger, cancel, |fragments, bits| {
        let first_count = first.edge_count();
        let selected = match operation {
            Operation::Intersection => select::collect(fragments, first_count, bits, ledger, cancel)?,
            Operation::Difference => difference::collect(fragments, first_count, false, bits, ledger, cancel)?,
            Operation::SymmetricDifference => difference::collect(fragments, first_count, true, bits, ledger, cancel)?,
        };
        let (left, right) = fragments.split_at(first_count);
        let actual = selected.as_slice();
        coverage::verify(operation, [left, right, actual], bits, ledger, cancel)?;
        prepare_selected(actual, bits, ledger, cancel, |_| Ok(()))
    })
}

/// 直接借用片段形成新来源，事件和冻结 Checker 消费同一批原轮廓。调用方可在规范化
/// 前核对候选实际携带的原轮廓。`bits` 来自原冻结边，片段描述和幅值已在本账目计量。
pub(super) fn prepare_selected<'l>(
    selected: &[PrimitiveFragment<'_, '_, '_>],
    bits: [u64; 2],
    ledger: &'l ResourceLedger,
    cancel: CancellationToken<'_>,
    verify_original: impl FnOnce(&[ContourInput<'_, '_, '_>]) -> Result<()>,
) -> Result<PreparedSupport<'l>> {
    with_open_fragments(selected, ledger, cancel, |contours| {
        prepare_contour_support(contours, selected.len(), bits, ledger, cancel, verify_original)
    })
}

/// 从实际输入和候选的逐载体开间核对普通交曲段，再规范化并独立检验冻结载荷。
pub(super) fn prepare_checked_intersection<'l>(
    fragments: [&[PrimitiveFragment<'_, '_, '_>]; 3],
    bits: [u64; 2],
    ledger: &'l ResourceLedger,
    cancel: CancellationToken<'_>,
) -> Result<PreparedSupport<'l>> {
    verify_intersection_coverage(fragments, bits, ledger, cancel)?;
    prepare_selected(fragments[2], bits, ledger, cancel, |_| Ok(()))
}

/// 核对候选的每个真实开间是否恰由两个原输入共同覆盖。
pub(super) fn verify_intersection_coverage(
    fragments: [&[PrimitiveFragment<'_, '_, '_>]; 3], bits: [u64; 2],
    ledger: &ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<()> {
    coverage::verify(Operation::Intersection, fragments, bits, ledger, cancel)
}

pub(super) use control::coverage_control_bytes;

/// 直线射影排序键用两个真实系数组合，有理分量的比较许可须覆盖乘积。
fn carrier_key_bits(h: u64) -> Result<u64> {
    h.checked_mul(2).and_then(|bits| bits.checked_add(1)).ok_or_else(overflow)
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod difference_tests;
