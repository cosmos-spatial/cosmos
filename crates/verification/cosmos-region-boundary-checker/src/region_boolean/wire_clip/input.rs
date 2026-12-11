use super::super::{CheckedRegion, Execution, input::Projection, invariant};
use crate::{PublishedRegion, error::{capacity_error, observe, require}};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{ArrangementMaterialStorage, ContourClosure, ContourInput, PrimitiveFragment, QuadraticInputLimbs};
use cosmos_runtime::BudgetedScratch;
use cosmos_support_checker::{
    CheckedEventEmbedding, ProjectionEdge, PublishedGeometryProjection, PublishedSupport, RegionOwnership,
    with_complete_contour_events, with_projected_fragments,
};
use core::{mem::size_of, ptr, slice};

/// 两个异型已发布目录按角色连续借用。同一数字投影不改换区域的真实闭游走。
enum Input<'a> {
    Wire(&'a PublishedSupport),
    Region(Projection<'a>),
}

impl PublishedGeometryProjection for Input<'_> {
    fn point_count(&self) -> usize {
        match self { Self::Wire(wire) => wire.point_count(), Self::Region(region) => region.point_count() }
    }

    fn edge_count(&self) -> usize {
        match self { Self::Wire(wire) => wire.edge_count(), Self::Region(region) => region.edge_count() }
    }

    fn point_limbs(&self, index: usize, cancel: CancellationToken<'_>) -> Result<[QuadraticInputLimbs<'_>; 2]> {
        match self {
            Self::Wire(wire) => wire.point_limbs(index, cancel),
            Self::Region(region) => region.point_limbs(index, cancel),
        }
    }

    fn visit_edges<'a>(
        &'a self, cancel: CancellationToken<'_>, visit: impl FnMut(ProjectionEdge<'a>) -> Result<()>,
    ) -> Result<()> {
        match self {
            Self::Wire(wire) => wire.visit_edges(cancel, visit),
            Self::Region(region) => region.visit_edges(cancel, visit),
        }
    }
}

pub(in crate::region_boolean) fn control_bytes() -> usize {
    size_of::<(
        [Input<'_>; 4], [BudgetedScratch<'_, usize>; 2], [BudgetedScratch<'_, ContourInput<'_, '_, '_>>; 2],
        [&[PrimitiveFragment<'_, '_, '_>]; 7], [ContourInput<'_, '_, '_>; 3], [&[ContourInput<'_, '_, '_>]; 4],
        [Result<ProjectionEdge<'_>>; 3], [Result<[QuadraticInputLimbs<'_>; 2]>; 3],
        [Result<CheckedRegion<'_>>; 2], [RegionOwnership<'_>; 2], [ArrangementMaterialStorage<'_, '_>; 2],
        [usize; 16], [Result<()>; 6], [CancellationToken<'_>; 5],
    )>()
}

impl<'l> Execution<'l, '_> {
    /// @brief 一次读取 A 的规范边和 B 的有向发布游走，借出实际混合嵌入与已核 B 材料。
    /// @post 角色 0 的每条规范边各为一条开放来源，无材料贡献。角色 1 的每条完整闭游走
    /// 沿实际发布后继及方向参与逐面传播。完整 Checker 核对同批几何和 B 成员。
    /// @complexity 适配线性访问 P 个点、N 条边和 C 个游走，重借有理及二次分量按位长计。
    /// 排列与独立核验沿用 Execution::arrange 和 Execution::check_input。
    /// @thread_safety 投影、布局及其不可变借用只活跃到消费函数返回，由同一账目计量。
    pub(in crate::region_boolean) fn with_wire_material<T>(
        &self, wire: &PublishedSupport, region: &PublishedRegion,
        consume: impl FnOnce(&CheckedEventEmbedding<'_, '_, '_, '_, '_, '_>, &CheckedRegion<'_>, usize, [u64; 2]) -> Result<T>,
    ) -> Result<T> {
        let cancel = self.cancel;
        let split = wire.edge_count();
        let count = split.checked_add(region.walk_count()).ok_or_else(capacity_error)?;
        let projections = [Input::Wire(wire), Input::Region(Projection { input: region })];
        with_projected_fragments(&projections, self.ledger, cancel, |fragments, bits| {
            let (wire_edges, mut tail) = fragments.split_at_checked(split).ok_or_else(invariant)?;
            let mut contours = BudgetedScratch::try_allocate(self.ledger, count)?;
            let mut owners = BudgetedScratch::try_allocate(self.ledger, count)?;
            for edge in wire_edges {
                observe(cancel)?;
                contours.push(ContourInput { fragments: slice::from_ref(edge), closure: ContourClosure::Open })?;
                owners.push(0)?;
            }
            for id in 0..region.walk_count() {
                observe(cancel)?;
                let len = region.walk(id).ok_or_else(invariant)?.edge_count();
                let (edges, rest) = tail.split_at_checked(len).ok_or_else(invariant)?;
                contours.push(ContourInput { fragments: edges, closure: ContourClosure::Closed })?;
                owners.push(1)?;
                tail = rest;
            }
            require(tail.is_empty())?;
            // 空批也保留本次适配的真实切片身份。
            let anchor = ContourInput { fragments: &fragments[..0], closure: ContourClosure::Open };
            let original = if count == 0 { &slice::from_ref(&anchor)[..0] } else { contours.as_slice() };
            with_complete_contour_events(original, fragments.len(), bits, self.ledger, cancel, |complete| {
                require(ptr::eq(original, complete.events().original_contours()))?;
                self.arrange(complete, original, |faces, embedding| {
                    let plan = faces.material_capacity()?;
                    let mut deltas = self.slots(plan.atom_slots())?;
                    let mut members = self.slots(plan.face_slots())?;
                    let mut queue = self.slots(plan.face_slots())?;
                    let owners = owners.as_slice();
                    let material = faces.material_for_input(owners, 2, 1, ArrangementMaterialStorage {
                        atom_deltas: deltas.as_mut_slice(), members: members.as_mut_slice(), queue: queue.as_mut_slice(),
                    }, cancel)?;
                    drop(queue);
                    let checked = self.check_input(&material, embedding, RegionOwnership {
                        contour_owners: owners, input_count: 2, input: 1,
                    })?;
                    consume(embedding, &checked, split, bits)
                })
            })
        })
    }
}
