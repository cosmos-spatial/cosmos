use super::{
    ContourRelationConclusion, ContourRelationStorage, contour_relation_capacity,
    kind::RelationScope, run::recognize_in_scope,
};
use crate::{
    complete_events::{check_complete_event_embedding, slots, with_complete_contour_events},
    error::observe,
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::ContourInput;
use cosmos_runtime::ResourceLedger;

mod control;
mod input;
mod integer;
mod self_relation;
pub use input::RawContourBatch;
pub use integer::{recognize_integer_cross_contour_relation, recognize_integer_self_relation};
pub use self_relation::{ContourSelfRelationConclusion, recognize_raw_self_relation};
#[cfg(test)]
mod tests;

const WORKING_SET_LIMIT: u64 = 16 * 1024 * 1024 * 1024;

/// @brief 从本批原始线弧轮廓判定是否存在穿越、接触或非零重叠。
/// @param[in] contours 片段依原始遍历次序给出，允许开放和闭合轮廓，以及空批次。
/// @param[in] cancel 按值复制的取消 token，`CancellationToken::empty()` 表示恒不取消。
/// @pre 所有片段使用相同单位、坐标系与平面方向，输入在同步调用期间保持有效且只读。
/// 正确的载体、非零片段、精确接头和闭合声明由本次计算核验。
/// @return 整批有效时给出一处真实关系及其原始出现，或完整排除后的无关系结论。
/// 空成员、断开的相邻片段或不成立的闭合声明返回 `ContractMismatch`。
/// 预算、实际申请失败、表示容量、检查和取消错误沿用各自类别。
/// @post 结果按值持有零起始的原轮廓及片段位置，全部调用暂存已归还。
/// @complexity N 为片段出现数，K 为实际闭盒候选对数，L 为精确数值分量位长。
/// 借用计量排序和候选扫描共需 O(N log(N+1)) 次比较及 O(K log(N+1)) 次索引操作。
/// 精确比较、归并与独立检查还按实际事件、来源和 L 收费。批量控制槽为 O(N+K)。
/// @note 不作网格转换。真实闭包围盒保留边角接触，圆弧始终使用解析参数。
/// 准备和几何阶段分别执行同一个 16 GiB 工作集上限；准备先按出现范围的和准入，
/// 一旦已登记范围连同地址表和固定控制超额即退出。几何阶段按描述及幅值的实际借用并集计量。
/// @thread_safety 调用私有账目和工作区。可并发借用同一输入或取消状态。
pub fn recognize_raw_contour_relation(
    contours: &[ContourInput<'_, '_, '_>],
    cancel: CancellationToken<'_>,
) -> Result<ContourRelationConclusion> {
    observe(cancel)?;
    let plan = input::measure(contours, WORKING_SET_LIMIT, 0, cancel)?;
    let ledger = ResourceLedger::new(
        plan.borrowed_bytes, control::geometry_bytes()?, WORKING_SET_LIMIT, WORKING_SET_LIMIT,
    )?;
    run(contours, &plan, &ledger, cancel, || {})
}

fn run(
    contours: &[ContourInput<'_, '_, '_>],
    plan: &input::BatchSize,
    ledger: &ResourceLedger,
    cancel: CancellationToken<'_>,
    before_commit: impl FnOnce(),
) -> Result<ContourRelationConclusion> {
    let result = recognize_checked(contours, plan.fragments, plan.component_bits, RelationScope::EntireBatch, ledger, cancel);
    finish(result, ledger, cancel, before_commit)
}

fn recognize_checked(
    contours: &[ContourInput<'_, '_, '_>],
    fragments: usize,
    component_bits: [u64; 2],
    scope: RelationScope,
    ledger: &ResourceLedger,
    cancel: CancellationToken<'_>,
) -> Result<ContourRelationConclusion> {
    with_complete_contour_events(
        contours, fragments, component_bits, ledger, cancel, |complete| {
            let checked = check_complete_event_embedding(complete, contours, ledger, cancel)?;
            let cap = contour_relation_capacity(&checked, cancel)?;
            recognize_in_scope(&checked, ContourRelationStorage {
                indices: slots(ledger, cap.indices_layout().capacity(), cancel)?.as_mut_slice(),
                workspace: slots(ledger, cap.workspace_layout().capacity(), cancel)?.as_mut_slice(),
            }, scope, cancel)
        },
    )
}

fn finish<T>(
    result: Result<T>,
    ledger: &ResourceLedger,
    cancel: CancellationToken<'_>,
    before_commit: impl FnOnce(),
) -> Result<T> {
    let sealed = ledger.seal();
    let value = result?;
    sealed?;
    before_commit();
    observe(cancel)?;
    Ok(value)
}
