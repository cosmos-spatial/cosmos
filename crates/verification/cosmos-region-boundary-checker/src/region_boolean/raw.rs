use super::{
    Execution, LineArc, PreparedRegion, PublishedRegion, WORKING_SET_LIMIT,
    control::control_bytes, invariant, is_clean_entry,
};
use crate::error::{cancel_at, capacity_error, observe};
use cosmos_foundation::{CancellationToken, ErrorStage, Result};
use cosmos_intersection::{ArrangementFaces, ArrangementMaterialStorage, ContourInput};
use cosmos_intersection::FillRule;
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use cosmos_support_checker::{
    CheckedEventEmbedding, RawContourBatch, RegionOwnership, with_complete_contour_events,
};
use core::mem::size_of;

/// @brief 从同一份材料的原始精确线弧边界构建并独立检查自持 Region。
/// @param contours 按各轮廓遍历方向提交片段，支持开放片段组合成完整边界及空批次。
/// @param cancel 同步调用的取消信号，空 token 表示恒不取消。
/// @pre 同批坐标单位、坐标系及平面方向一致，输入在调用期间有效且只读。
/// @return 轮廓与片段声明错误、严格材料方程拒绝、精确容量、预算、申请失败及取消保持各自类别。
/// @post 原始出现每条开边仅覆盖一次，选中面取 1、外部取 0，边界材料在左。
/// 边界按稳定编号发布，保留解析圆弧及精确坐标，可在原输入和调用暂存归还后继续运算。
/// @complexity N 为原始片段数，K 为实际闭盒候选对数，C 为轮廓数。准备与闭盒扫描
/// 用 O(N log(N+1)) 次比较与 O(K log(N+1)) 次索引操作。归并、独立检查、面构建
/// 和编号按实际事件、面、来源、访问见证和数值位长计量，单输入归属需 C 个槽。
/// @note 精确点接触由真实环序和全局面成员裁决。逐出现准备上界和几何阶段实际借用并集
/// 各受 16 GiB 上限约束。空批次的唯一面是无界外部。
/// @thread_safety 独占调用账目和暂存，最后一次取消观察在全部暂存归还后。
pub fn publish_raw_directed_region(
    contours: &[ContourInput<'_, '_, '_>],
    cancel: CancellationToken<'_>,
) -> Result<PublishedRegion> {
    publish_raw_directed_region_with_outer_control(contours, cancel, 0)
}

/// 库内适配入口。两阶段均计入额外上层控制费。轮廓可读对象及其实际借用的幅值
/// 随原始批次统一计量，调用者只传未被该批次覆盖、发布期间仍存活的控制字节。
/// 几何、检查与错误沿用 [`publish_raw_directed_region`]。
pub fn publish_raw_directed_region_with_outer_control(
    contours: &[ContourInput<'_, '_, '_>],
    cancel: CancellationToken<'_>,
    outer_control: u64,
) -> Result<PublishedRegion> {
    observe(cancel)?;
    let prepare = preparation_control_bytes().checked_add(outer_control).ok_or_else(capacity_error)?;
    let batch = RawContourBatch::measure(contours, WORKING_SET_LIMIT, prepare, cancel)?;
    let geometry = geometry_control_bytes()?.checked_add(outer_control).ok_or_else(capacity_error)?;
    let ledger = ResourceLedger::new(batch.borrowed_bytes(), geometry, WORKING_SET_LIMIT, WORKING_SET_LIMIT)?;
    run(&batch, &ledger, cancel, || {})
}

fn preparation_control_bytes() -> u64 {
    // 准入期间保留发布入口的参数、传参及错误转交结果。
    size_of::<(
        [&[ContourInput<'_, '_, '_>]; 2], [CancellationToken<'_>; 2],
        [u64; 2], Result<RawContourBatch<'_, '_, '_, '_>>, Result<PublishedRegion>, Result<()>,
    )>() as u64
}

pub(crate) fn geometry_control_bytes() -> Result<u64> {
    // 复用完整线弧上界，另记原始批次的同步适配、材料归属 owner 与发布终裁交接。
    let raw = size_of::<(
        RawContourBatch<'_, '_, '_, '_>, Result<RawContourBatch<'_, '_, '_, '_>>,
        [(&Execution<'_, '_>, &RawContourBatch<'_, '_, '_, '_>); 3],
        [&[ContourInput<'_, '_, '_>]; 3], [CancellationToken<'_>; 4], [u64; 3], [usize; 3],
        BudgetedScratch<'_, usize>, Result<BudgetedScratch<'_, usize>>,
        [Result<PreparedRegion<'_>>; 3], Result<PublishedRegion>, RegionOwnership<'_>,
    )>();
    let raw = u64::try_from(raw).map_err(|_| capacity_error())?;
    control_bytes(LineArc)?.checked_add(raw).ok_or_else(capacity_error)
}

/// 已取得同账精确适配暂存的严格准备入口。调用者提供实际片段数与分量位长上界。
/// 暂存完整归还后才能结束准备结果，独立嵌入、真面检查和发布沿原严格路径。
pub(crate) fn prepare_accounted_strict_contours<'l>(
    contours: &[ContourInput<'_, '_, '_>], count: usize, widths: [u64; 2],
    ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<PreparedRegion<'l>> {
    let execution = Execution { ledger, cancel, domain: LineArc };
    with_complete_contour_events(contours, count, widths, ledger, cancel, |complete| {
        execution.arrange(complete, contours, |faces, embedding| {
            execution.prepare_strict(faces, embedding, contours.len())
        })
    })
}

/// 已由调用者核定来源并计量的生成闭轮廓，通过同一精确事件、填充验证与编号交付。
pub(crate) fn prepare_accounted_filled_contours<'l>(
    contours:&[ContourInput<'_, '_, '_>],count:usize,widths:[u64;2],rule:FillRule,
    ledger:&'l ResourceLedger,cancel:CancellationToken<'_>,
) -> Result<PreparedRegion<'l>> {
    let execution=Execution {ledger,cancel,domain:LineArc};
    with_complete_contour_events(contours,count,widths,ledger,cancel,|complete| {
        execution.arrange(complete,contours,|faces,embedding|execution.prepare_fill(faces,embedding,rule))
    })
}

pub(crate) fn filling_control_bytes()->u64 {super::winding::fixed_control_bytes()}

fn run(
    batch: &RawContourBatch<'_, '_, '_, '_>,
    ledger: &ResourceLedger,
    cancel: CancellationToken<'_>,
    before_commit: impl FnOnce(),
) -> Result<PublishedRegion> {
    let entry = observe(cancel);
    if !is_clean_entry(ledger) {
        entry?;
        return Err(invariant());
    }
    let execution = Execution { ledger, cancel, domain: LineArc };
    let result = entry.and_then(|()| {
        batch.with_complete_events(ledger, cancel, |complete| {
            let contours = batch.contours();
            execution.arrange(complete, contours, |faces, embedding| {
                execution.prepare_strict(faces, embedding, contours.len())
            })
        })
    }).and_then(|prepared| {
        before_commit();
        prepared.finish(cancel)
    });
    if result.is_err() {
        ledger.seal()?;
    }
    result
}

impl<'l> Execution<'l, '_> {
    pub(super) fn prepare_strict(
        &self,
        faces: &ArrangementFaces<'_, '_, '_, '_, '_>,
        embedding: &CheckedEventEmbedding<'_, '_, '_, '_, '_, '_>,
        contour_count: usize,
    ) -> Result<PreparedRegion<'l>> {
        // 每个原始轮廓都属于唯一材料 0，开放声明仅约束轮廓自身的邻接。
        let owners = self.slots::<usize>(contour_count)?;
        let owners = owners.as_slice();
        let plan = faces.material_capacity()?;
        let mut deltas = self.slots(plan.atom_slots())?;
        let mut members = self.slots(plan.face_slots())?;
        let candidate = faces.material_for_input(owners, 1, 0, ArrangementMaterialStorage {
            atom_deltas: deltas.as_mut_slice(), members: members.as_mut_slice(),
            queue: self.slots(plan.face_slots())?.as_mut_slice(),
        }, self.cancel)?;
        let checked = self.check_input(&candidate, embedding, RegionOwnership {
            contour_owners: owners, input_count: 1, input: 0,
        }).map_err(cancel_at(ErrorStage::CandidateValidation))?;
        self.number(&checked)
    }
}

#[cfg(test)]
#[path = "raw_tests.rs"]
mod tests;
