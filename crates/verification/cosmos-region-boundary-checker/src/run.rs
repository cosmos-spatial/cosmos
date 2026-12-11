use crate::{
    arrangement, blocks, capacity::{self, RegionBoundaryCheckStorage}, components,
    error::{capacity_error, observe, rejected, require}, points,
    source::{CheckedRegion, Source}, walks,
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::SupportPredicates;
use cosmos_region_boundary::RegionBoundaryNumbering;
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

/// 成功凭据仅借用实际受检编号候选。其来源材料与请求提供的已检材料为同一对象。
pub struct CheckedRegionBoundaryNumbering<'c, 's, 'o> {
    candidate: &'c RegionBoundaryNumbering<'s, 'o>,
}

impl<'c, 's, 'o> CheckedRegionBoundaryNumbering<'c, 's, 'o> {
    pub fn candidate(&self) -> &'c RegionBoundaryNumbering<'s, 'o> { self.candidate }
}

/// @brief 对实际编号候选独立核对规范边界。已检材料可来自单输入，或来自双输入正则化交集、并集或差集。
/// 双输入的请求运算由材料 Checker 认证，当前检查以该材料凭据为依据。
/// @pre `checked` 与候选来源必须借用同一不可变材料，工作区由调用方预留并计量。
/// @post 成功值绑定实际候选，保证完整有向边界、真扇区后继、开集分量、
/// 解析规范分割、稳定编号及引用归属均通过核验。取消、短区或候选不符均不签发。
/// @complexity V 为细分顶点数、H 为半边数、F 为真面数，A 为选中圆子弧数，
/// L 为所用精确比较的最大有理分量位长。时间 O((H+F) log(F+1)+(V+H+A log(A+1))L³)，
/// O(V+H+F) 索引槽、O(L) 位幅值暂存及常量栈控制。没有动态分配。
/// @thread_safety 无共享可写状态，返回后可立即重用全部暂存。
pub fn verify_region_boundary_numbering<'c, 's, 'o>(
    checked: &CheckedRegion<'s>,
    candidate: &'c RegionBoundaryNumbering<'s, 'o>,
    storage: RegionBoundaryCheckStorage<'_>,
    cancel: CancellationToken<'_>,
) -> Result<CheckedRegionBoundaryNumbering<'c, 's, 'o>> {
    observe(cancel)?;
    let source = Source::bind(checked, candidate)?;
    let plan = capacity::plan(&source, cancel)?;
    verify_planned(source, storage, &plan, cancel)
}

/// 在当前账目内为同一不可变候选定容、申请并核验。两块暂存在返回前归还。
pub(crate) fn check_budgeted_numbering<'c, 's, 'o>(
    checked: &CheckedRegion<'s>, candidate: &'c RegionBoundaryNumbering<'s, 'o>,
    ledger: &ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<CheckedRegionBoundaryNumbering<'c, 's, 'o>> {
    observe(cancel)?;
    let source = Source::bind(checked, candidate)?;
    let plan = capacity::plan(&source, cancel)?;
    let mut indices = BudgetedScratch::try_allocate_filled(ledger, plan.indices_layout().capacity(), 0, cancel)?;
    let mut workspace = BudgetedScratch::try_allocate_filled(ledger, plan.workspace_layout().capacity(), 0, cancel)?;
    verify_planned(source, RegionBoundaryCheckStorage {
        indices: indices.as_mut_slice(), workspace: workspace.as_mut_slice(),
    }, &plan, cancel)
}

fn verify_planned<'c, 's, 'o>(
    source: Source<'c, 's, 'o>, storage: RegionBoundaryCheckStorage<'_>,
    plan: &capacity::RegionBoundaryCheckCapacity, cancel: CancellationToken<'_>,
) -> Result<CheckedRegionBoundaryNumbering<'c, 's, 'o>> {
    let candidate = source.candidate;
    let indices = storage.indices.get_mut(..plan.indices_layout().capacity()).ok_or_else(capacity_error)?;
    let workspace = storage.workspace.get_mut(..plan.workspace_layout().capacity()).ok_or_else(capacity_error)?;
    let faces = source.material.faces();
    let skeleton = faces.components();
    let face_count = faces.face_count();
    let subedge_count = skeleton.half_edge_count() / 2;
    let (parent, indices) = indices.split_at_mut(face_count);
    let (root_labels, indices) = indices.split_at_mut(face_count);
    let (marks, indices) = indices.split_at_mut(skeleton.vertex_count());
    let (next, scratch) = indices.split_at_mut(subedge_count);

    source.verify_maps(cancel)?;
    let selected = arrangement::successors(source.material, next, cancel)?;
    require(selected == source.partition.piece_count())?;
    components::verify_faces(&source, parent, root_labels, &mut scratch[..face_count], cancel)?;
    // 分量逆向占用表、圆弧排序和两次覆盖核对依次复用同一暂存。
    let scratch = &mut scratch[..subedge_count];
    if selected > 0 {
        let comparison = plan.comparison.as_ref().ok_or_else(rejected)?;
        let mut predicates = SupportPredicates::new(workspace, comparison, cancel)?;
        points::mark_branches(source.material, marks, &mut predicates, cancel)?;
        points::mark_circle_anchors(skeleton, next, scratch, marks, &mut predicates, cancel)?;
        points::verify_points(&source, marks, &mut predicates, cancel)?;
        blocks::verify_blocks(&source, marks, next, scratch, parent, root_labels, &mut predicates, cancel)?;
        blocks::verify_edge_order(&source, workspace, cancel)?;
    }
    walks::verify_source_walks(&source, next, cancel)?;
    walks::verify_walks(&source, &mut scratch[..candidate.edge_count()], cancel)?;
    components::verify_members(&source, cancel)?;
    observe(cancel)?;
    Ok(CheckedRegionBoundaryNumbering { candidate })
}
