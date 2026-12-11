use crate::{
    CheckedEventEmbedding,
    check::ExactNumbers,
    error::{observe, overflow, require},
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{ArrangementComponents, ArrangementFaces, ArrangementMaterial, SupportPredicates};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

mod axis_query;
mod boolean;
mod capacity;
mod groups;
mod input_pair;
#[cfg(test)]
mod input_pair_test;
mod intersection;
mod material;
mod probe;
mod program;
mod projection;
mod subdivision;
#[cfg(test)]
mod tests;
mod topology;
mod union_find;
mod winding;

pub use boolean::verify_arrangement_boolean;
pub use capacity::{RegionCheckCapacity, region_check_capacity};
pub use input_pair::{check_budgeted_arrangement_input_pair, verify_arrangement_input_pair};
pub use intersection::verify_arrangement_intersection;
pub use program::{check_budgeted_arrangement_program, material_program_check_control_bytes};
pub use winding::check_budgeted_arrangement_fill;

type Skeleton<'s, 'a, 'n, 'd> = ArrangementComponents<'s, 'a, 'n, 'd>;

/// 材料按实际字段定容新增的固定控制。外层计划及其交接按实际类型另计。
pub fn region_width_control_bytes() -> usize {
    use cosmos_intersection::{
        ArrangementFaces, FragmentIntersectionPoint, PrimitiveFragment,
    };
    use cosmos_numeric::RationalRef;
    use core::mem::size_of;

    // 逐条观察载体、细分点及见证时复用描述和结果槽。
    let scan = size_of::<(
        [u64; 12], Result<Option<[u64; 3]>>, [usize; 3],
        PrimitiveFragment<'_, '_, '_>, [&RationalRef<'_, '_>; 3],
        FragmentIntersectionPoint<'_, '_, '_, '_, '_>, Option<&RationalRef<'_, '_>>,
        CancellationToken<'_>,
    )>();
    // 环序短借与轴片对的第二个许可在不同阶段。两者以保守合计登记。
    let execution = size_of::<(
        Geometry<'_, '_, '_, '_, '_, '_, '_>, Result<SupportPredicates<'_, '_>>, u64,
    )>();
    ArrangementFaces::probe_width_control_bytes() + scan + execution
}

pub(super) struct Geometry<'v, 's, 'a, 'n, 'd, 'w, 'c> {
    skeleton: &'v Skeleton<'s, 'a, 'n, 'd>,
    numbers: ExactNumbers<'w, 'c>,
}

/// 此次调用的权威轮廓归属和选中输入。
pub struct RegionOwnership<'a> {
    pub contour_owners: &'a [usize],
    pub input_count: usize,
    pub input: usize,
}

/// 必须按 `region_check_capacity` 预留并计量的独占已初始化区。
pub struct RegionCheckStorage<'w> {
    pub indices: &'w mut [u64],
    pub workspace: &'w mut [u32],
}

/// 材料 Checker 签发的库内只读凭据。单输入凭据绑定实际候选、原始轮廓归属及选中输入。
/// 双输入凭据绑定实际组合候选、请求的正则布尔及两份有序材料。
/// 填充凭据绑定实际候选、权威填充规则和具有闭合来源的同一事件嵌入。
pub struct CheckedArrangementRegion<'s, 'm, 'o, 'a, 'n, 'd, 'v> {
    candidate: &'v ArrangementMaterial<'m, 'o, 's, 'a, 'n, 'd>,
}

impl<'s, 'm, 'o, 'a, 'n, 'd, 'v> CheckedArrangementRegion<'s, 'm, 'o, 'a, 'n, 'd, 'v> {
    pub fn material(&self) -> &'v ArrangementMaterial<'m, 'o, 's, 'a, 'n, 'd> {
        self.candidate
    }
}

/// @brief 对已独立核过原事件的实际二维候选核对细分、真实面与选中输入的材料成员。
/// @pre `embedding` 必须绑定候选所借的事件版本，且 `ownership` 来自本次调用的原始归属。
/// 工作区由外层预留并计量，入参的全部活存储及执行控制另外计入外层工作集。
/// @post 返回视图绑定实际不可变候选，其选中输入满足规范 01 §4.20 的 N/O 判据。
/// @complexity V 顶点、E 子边、A 原子边、J 来源、C 分量、F 真面、T 闭盒树实际访问节点，
/// 所需暂存随 V+E+A+C+F 线性增长，独占幅值为 O(L) 位。精确操作次数由这些量的线性或排序项、
/// C 次对坏高度表的二分，以及 T 次经闭盒筛选的查询决定，单次保守 O(L³)。
/// @note 错误、取消及容量失败不签发交接，公开规范 Region 是后继消费者。
/// @thread_safety 无共享可写状态，无分配；全部检查工作区在返回后可复用。
pub fn verify_arrangement_region<'s, 'm, 'o, 'a, 'n, 'd, 'v>(
    candidate: &'v ArrangementMaterial<'m, 'o, 's, 'a, 'n, 'd>,
    embedding: &CheckedEventEmbedding<'_, '_, '_, '_, '_, '_>,
    ownership: RegionOwnership<'_>,
    work: RegionCheckStorage<'_>,
    cancel: CancellationToken<'_>,
) -> Result<CheckedArrangementRegion<'s, 'm, 'o, 'a, 'n, 'd, 'v>> {
    bind(candidate, embedding, ownership, cancel)?;
    let plan = region_check_capacity(candidate, cancel)?;
    verify_planned_geometry(candidate.faces(), work, &plan, cancel)?;
    material::verify(candidate, cancel)?;
    observe(cancel)?;
    Ok(CheckedArrangementRegion { candidate })
}

/// @brief 按实际候选只规划一次，使用同一账目取得独占工作区后完成全部材料核对。
/// @pre 账目已登记本次调用的固定控制和仍活借用，来源与工作区合同沿用 `verify_arrangement_region`。
/// @post 凭据只借受检候选。返回前归还动态工作区，取消、预算、申请和候选错误原传。
pub fn check_budgeted_arrangement_region<'s, 'm, 'o, 'a, 'n, 'd, 'v>(
    candidate: &'v ArrangementMaterial<'m, 'o, 's, 'a, 'n, 'd>,
    embedding: &CheckedEventEmbedding<'_, '_, '_, '_, '_, '_>,
    ownership: RegionOwnership<'_>,
    ledger: &ResourceLedger,
    cancel: CancellationToken<'_>,
) -> Result<CheckedArrangementRegion<'s, 'm, 'o, 'a, 'n, 'd, 'v>> {
    bind(candidate, embedding, ownership, cancel)?;
    verify_budgeted_geometry(candidate, ledger, cancel)?;
    material::verify(candidate, cancel)?;
    observe(cancel)?;
    Ok(CheckedArrangementRegion { candidate })
}

fn verify_budgeted_geometry(
    candidate: &ArrangementMaterial<'_, '_, '_, '_, '_, '_>,
    ledger: &ResourceLedger,
    cancel: CancellationToken<'_>,
) -> Result<()> {
    let plan = region_check_capacity(candidate, cancel)?;
    let mut indices = BudgetedScratch::try_allocate_filled(ledger, plan.indices_layout().capacity(), 0, cancel)?;
    let mut workspace = BudgetedScratch::try_allocate_filled(ledger, plan.workspace_layout().capacity(), 0, cancel)?;
    verify_planned_geometry(candidate.faces(), RegionCheckStorage {
        indices: indices.as_mut_slice(), workspace: workspace.as_mut_slice(),
    }, &plan, cancel)
}

fn bind(
    candidate: &ArrangementMaterial<'_, '_, '_, '_, '_, '_>,
    embedding: &CheckedEventEmbedding<'_, '_, '_, '_, '_, '_>,
    ownership: RegionOwnership<'_>, cancel: CancellationToken<'_>,
) -> Result<()> {
    bind_embedding(candidate, embedding, cancel)?;
    material::verify_binding(candidate, ownership, cancel)
}

fn bind_embedding(
    candidate: &ArrangementMaterial<'_, '_, '_, '_, '_, '_>,
    embedding: &CheckedEventEmbedding<'_, '_, '_, '_, '_, '_>,
    cancel: CancellationToken<'_>,
) -> Result<()> {
    observe(cancel)?;
    let faces = candidate.faces();
    let skeleton = faces.components();
    require(core::ptr::eq(
        skeleton.rotation().events(),
        embedding.events(),
    ))
}

fn verify_planned_geometry(
    faces: &ArrangementFaces<'_, '_, '_, '_, '_>,
    work: RegionCheckStorage<'_>, plan: &RegionCheckCapacity, cancel: CancellationToken<'_>,
) -> Result<()> {
    let skeleton = faces.components();
    let indices = work
        .indices
        .get_mut(..plan.indices_layout().capacity())
        .ok_or_else(overflow)?;
    let words = work
        .workspace
        .get_mut(..plan.workspace_layout().capacity())
        .ok_or_else(overflow)?;
    let (compare, words) = words.split_at_mut(plan.compare.amplitude_layout().capacity());
    let (affine, words) = words.split_at_mut(plan.affine);
    let (pair_work, words) = words.split_at_mut(plan.pair_work);
    let (pair_output, reader) = words.split_at_mut(plan.pair_output);
    let predicates = SupportPredicates::new(compare, &plan.compare, cancel)?;
    let numbers = ExactNumbers { predicates, cancel };
    let mut geom = Geometry { skeleton, numbers };
    let v = skeleton.vertex_count();
    let h = skeleton.half_edge_count();
    let c = skeleton.components().len();
    let (vertices, indices) = indices.split_at_mut(v);
    let (half_marks, indices) = indices.split_at_mut(h);
    let (vertex_parent, indices) = indices.split_at_mut(v);
    let (vertex_weight, indices) = indices.split_at_mut(v);
    let (root_labels, indices) = indices.split_at_mut(v);
    let (label_roots, indices) = indices.split_at_mut(c);
    subdivision::verify(&mut geom, vertices)?;
    {
        // 仿射区按环序许可独占，比较区只在本步骤重借对应前缀。
        let predicates = geom.numbers.predicates.reborrow_with_capacity(&plan.germ)?;
        let mut germ = Geometry { skeleton, numbers: ExactNumbers { predicates, cancel } };
        topology::verify_cycles(&mut germ, half_marks, affine)?;
    }
    topology::verify_components(
        &mut geom,
        vertices,
        vertex_parent,
        vertex_weight,
        root_labels,
        label_roots,
    )?;

    let (edges, indices) = indices.split_at_mut(h / 2);
    let (tree, indices) = indices.split_at_mut(plan.tree);
    let (heights, indices) = indices.split_at_mut(plan.heights);
    let (links, group_work) = indices.split_at_mut(c);
    let mut pair = axis_query::PairScratch {
        work: pair_work,
        output: pair_output,
        carrier_bits: plan.carrier_bits,
        endpoint_bits: plan.endpoint_bits,
    };
    let index = projection::Projection::build(edges, tree, &mut geom)?;
    probe::verify(
        faces, &mut geom, vertices, &index, heights, links, reader, &mut pair,
    )?;
    groups::verify(faces, links, group_work, cancel)
}
