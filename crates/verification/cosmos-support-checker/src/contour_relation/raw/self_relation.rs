use super::{WORKING_SET_LIMIT, control, finish, input, recognize_checked};
use super::super::kind::RelationScope;
use crate::{
    ContourRelationReport, ContourSelfRelationConclusionKind,
    complete_events::slots,
    error::{observe, overflow},
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{ContourInput, SupportPredicates};
use cosmos_numeric::quadratic_comparison_capacity;
use cosmos_runtime::ResourceLedger;

#[cfg(test)]
mod tests;

/// 原始批次中各轮廓的自身关系结论。报告持有原始位置，可脱离输入和暂存读取。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ContourSelfRelationConclusion(Option<ContourRelationReport>);

impl ContourSelfRelationConclusion {
    /// 给出自身关系的成功类别。否定覆盖本批的每条轮廓。
    pub fn kind(&self) -> ContourSelfRelationConclusionKind {
        match self.0 {
            Some(_) => ContourSelfRelationConclusionKind::HasSelfRelation,
            None => ContourSelfRelationConclusionKind::NoSelfRelation,
        }
    }

    /// 返回某条轮廓的一处自身关系。无报告表示各轮廓均无自身关系。
    pub fn report(&self) -> Option<ContourRelationReport> {
        self.0
    }
}

/// @brief 在同一批原始线弧轮廓中查询一处同轮廓穿越、接触或非零重叠。
/// @param[in] contours 共用坐标系及单位的有序原始轮廓，允许开放、闭合及空批次。
/// @param[in] cancel 同步调用的取消 token，`CancellationToken::empty()` 表示恒不取消。
/// @return 报告保留本批从零开始的轮廓、片段位置。无报告表示每条轮廓均无自身关系。
/// @post 全部输入已通过片段及连接资格核验，暂存已经真实归还、封账并观察取消。
/// 空成员、断开和假闭合返回 `ContractMismatch`，其余资格、资源和取消错误原样传递。
/// @complexity 批量借用计量用 O(R log(R+1)) 次范围比较和 O(R) 个暂存槽，R 为非空范围数。
/// 关系搜索时间为各含多片段轮廓的完整精确事件、嵌入检查和分类成本之和，候选只含
/// 同轮廓闭盒对。单片段和见证后的轮廓只核验资格，对 N 个片段用 O(N L³) 时间和
/// O(L) 位幅值区，L 为该轮廓的实际分量位长。几何暂存峰值取各条轮廓的峰值中最大者。
/// @note 准备和几何沿用 16 GiB 受控工作集。整批实际借用在顺序几何阶段持续计入。
/// @thread_safety 同步只读，暂存和账目由本次调用独占，允许并发读取同一输入。
pub fn recognize_raw_self_relation(
    contours: &[ContourInput<'_, '_, '_>],
    cancel: CancellationToken<'_>,
) -> Result<ContourSelfRelationConclusion> {
    observe(cancel)?;
    let borrowed = input::measure(
        contours, WORKING_SET_LIMIT, control::self_relation_preparation_bytes()?, cancel,
    )?.borrowed_bytes;
    let ledger = ResourceLedger::new(
        borrowed, control::self_relation_geometry_bytes()?, WORKING_SET_LIMIT, WORKING_SET_LIMIT,
    )?;
    run(contours, &ledger, cancel, || {})
}

fn run(
    contours: &[ContourInput<'_, '_, '_>],
    ledger: &ResourceLedger,
    cancel: CancellationToken<'_>,
    before_commit: impl FnOnce(),
) -> Result<ContourSelfRelationConclusion> {
    finish(find(contours, ledger, cancel), ledger, cancel, before_commit)
}

pub(super) fn find(
    contours: &[ContourInput<'_, '_, '_>],
    ledger: &ResourceLedger,
    cancel: CancellationToken<'_>,
) -> Result<ContourSelfRelationConclusion> {
    let mut report = None;
    for (index, contour) in contours.iter().enumerate() {
        let bits = input::contour_bits(contour, cancel)?;
        let fragments = contour.fragments.len();
        // 一条合格的非零线段或非整圆弧只有一次经过。完整事件仅用于继续找见证。
        if report.is_some() || fragments == 1 {
            let capacity = quadratic_comparison_capacity(bits[0].max(bits[1]))?;
            let mut workspace = slots(ledger, capacity.amplitude_layout().capacity(), cancel)?;
            SupportPredicates::new(workspace.as_mut_slice(), &capacity, cancel)?
                .validate_contour(contour, bits)?;
            continue;
        }
        let local = recognize_checked(core::slice::from_ref(contour), fragments, bits, RelationScope::EntireBatch, ledger, cancel)?;
        if let Some(local) = local.report() {
            let contour = u64::try_from(index).map_err(|_| overflow())?;
            report = Some(local.at_batch_contour(contour));
        }
    }
    Ok(ContourSelfRelationConclusion(report))
}
