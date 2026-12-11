
use super::{CheckedRegion, Execution, InputDomain, PublishedRegion, invariant, local_intersection::CheckedSources};
use crate::{PublishedRegionEdge, PublishedRegionGeometry, error::{capacity_error, observe, require}};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, ErrorStage, Result};
use cosmos_intersection::{ContourClosure, ContourInput, QuadraticInputLimbs};
use cosmos_runtime::BudgetedScratch;
use cosmos_support_checker::{ProjectionEdge, PublishedGeometryProjection, with_complete_contour_events, with_projected_fragments};
use core::ptr;

impl<'l> Execution<'l, '_> {
    /// 从两份发布结果的闭游走建立共同排列和经独立核对的材料归属。
    pub(super) fn adapt<T>(
        &self,
        inputs: [&PublishedRegion; 2],
        consume: &impl Fn(&CheckedRegion<'_>, &CheckedRegion<'_>) -> Result<T>,
    ) -> Result<T> {
        self.with_contours(inputs, |source| self.adapt_bound(inputs, source, consume))
    }

    /// @brief 只接受由局部目录独立核验生成的完整来源绑定。
    /// @pre 账目已登记请求的原冻结区域和局部资源，入口为线弧局部布尔。
    /// @post 在读取任何投影片段前检查实际持有者、左右角色和账目，再由同一绑定派生轮廓。
    /// @complexity 持有者检查 O(1)，其余只访问窗口和大侧保留的原游走并沿用通用排列。
    pub(super) fn adapt_local<T>(
        &self, inputs: [&PublishedRegion; 2], source: &CheckedSources<'_, '_>,
        consume: impl FnOnce(&CheckedRegion<'_>, &CheckedRegion<'_>) -> Result<T>,
    ) -> Result<T> {
        observe(self.cancel)?;
        let actual = source.inputs();
        require(self.domain == InputDomain::LineArc && source.matches_ledger(self.ledger)
            && actual.into_iter().zip(inputs).all(|(bound, requested)| ptr::eq(bound, requested)))?;
        self.with_projected_contours(actual, source.projections(), source.walk_counts(),
            |role, index| source.walk_len(role, index),
            |bound| self.adapt_bound(inputs, bound, consume))
    }

    fn adapt_bound<T>(
        &self, inputs: [&PublishedRegion; 2], source: BoundContours<'_, '_, '_, '_, 2>,
        consume: impl FnOnce(&CheckedRegion<'_>, &CheckedRegion<'_>) -> Result<T>,
    ) -> Result<T> {
        let contours = source.contours();
        let mut owners = BudgetedScratch::try_allocate(self.ledger, contours.len())?;
        for (owner, walks) in source.walk_counts.into_iter().enumerate() {
            for _ in 0..walks {
                observe(self.cancel)?;
                owners.push(owner)?;
            }
        }
        require(owners.as_slice().len() == contours.len())?;
        with_complete_contour_events(contours, source.edges, source.bits, self.ledger, self.cancel, |complete| {
            source.verify(inputs, complete.events().original_contours(), self.cancel)?;
            self.arrange(complete, contours, |faces, embedding| {
                self.with_checked_inputs(faces, embedding, owners.as_slice(), consume)
            })
        })
    }

    /// @brief 按发布对象的实际游走次序建立完整来源切片。
    /// @post 准入后只可借用不可变的绑定。点目录每稳定编号重借一次，闭游走每出现边读取一次。
    /// @complexity N 为边数，P 为点数，W 为游走数，L 为最大有理位长。
    /// O((P+N)L³+W) 时间，O(P+N+W) 个描述槽和 O(L) 位暂存。
    /// @thread_safety 同步调用独占暂存，返回值不能携带轮廓或发布借用。
    pub(super) fn with_contours<const N: usize, T>(
        &self,
        inputs: [&PublishedRegion; N],
        consume: impl FnOnce(BoundContours<'_, '_, '_, '_, N>) -> Result<T>,
    ) -> Result<T> {
        if self.domain == InputDomain::SegmentsOnly {
            for input in inputs {
                if !input.is_segment_domain(self.cancel)? { return Err(outside_segment_domain()); }
            }
        }
        let source = inputs.map(|input| Projection { input });
        self.with_projected_contours(inputs, &source, inputs.map(PublishedRegion::walk_count), |role, id| {
            Ok(inputs[role].walk(id).ok_or_else(invariant)?.edge_count())
        }, consume)
    }

    /// 仅供本模块的完整路径和已检局部路径组装，按同一来源的角色连续组成闭轮廓。
    fn with_projected_contours<const N: usize, T>(
        &self, inputs: [&PublishedRegion; N], projections: &[impl PublishedGeometryProjection; N],
        walk_counts: [usize; N],
        walk_len: impl Fn(usize, usize) -> Result<usize>,
        consume: impl FnOnce(BoundContours<'_, '_, '_, '_, N>) -> Result<T>,
    ) -> Result<T> {
        let count = walk_counts.iter().try_fold(0usize, |total, &length| {
            total.checked_add(length).ok_or_else(capacity_error)
        })?;
        with_projected_fragments(projections, self.ledger, self.cancel, |fragments, bits| {
            let mut contours = BudgetedScratch::try_allocate(self.ledger, count)?;
            let mut tail = fragments;
            for (role, length) in walk_counts.into_iter().enumerate() {
                for id in 0..length {
                    observe(self.cancel)?;
                    let len = walk_len(role, id)?;
                    let (row, rest) = tail.split_at_checked(len).ok_or_else(invariant)?;
                    contours.push(ContourInput { fragments: row, closure: ContourClosure::Closed })?;
                    tail = rest;
                }
            }
            require(tail.is_empty())?;
            // 空批也指向本次作用域内实际存在的锚，而非各空 owner 共用的空地址。
            let anchor = ContourInput { fragments: &fragments[..0], closure: ContourClosure::Closed };
            let rows = if count == 0 { &core::slice::from_ref(&anchor)[..0] } else { contours.as_slice() };
            consume(BoundContours { inputs, contours: rows, edges: fragments.len(), bits, walk_counts })
        })
    }
}

/// 只由发布目录的封闭投影构造。角色顺序及不可变轮廓切片同时绑定。
/// 归还投影暂存即失效，不能用等值的其他结果、重排切片或另一调用的切片交换。
pub(super) struct BoundContours<'r, 's, 'a, 'n, const N: usize> {
    inputs: [&'r PublishedRegion; N],
    contours: &'s [ContourInput<'a, 'n, 'n>],
    edges: usize,
    bits: [u64; 2],
    walk_counts: [usize; N],
}

impl<'r, 's, 'a, 'n, const N: usize> BoundContours<'r, 's, 'a, 'n, N> {
    pub(super) fn contours(&self) -> &'s [ContourInput<'a, 'n, 'n>] { self.contours }
    pub(super) fn edge_count(&self) -> usize { self.edges }
    pub(super) fn component_bits(&self) -> [u64; 2] { self.bits }

    pub(super) fn verify(
        &self, inputs: [&PublishedRegion; N], contours: &[ContourInput<'_, '_, '_>],
        cancel: CancellationToken<'_>,
    ) -> Result<()> {
        observe(cancel)?;
        require(self.inputs.into_iter().zip(inputs).all(|(bound, actual)| ptr::eq(bound, actual))
            && ptr::eq(self.contours, contours))
    }
}

pub(super) struct Projection<'a> {
    pub(super) input: &'a PublishedRegion,
}

impl PublishedGeometryProjection for Projection<'_> {
    fn point_count(&self) -> usize { self.input.point_count() }
    fn edge_count(&self) -> usize { self.input.edge_count() }

    fn point_limbs(&self, index: usize, cancel: CancellationToken<'_>) -> Result<[QuadraticInputLimbs<'_>; 2]> {
        observe(cancel)?;
        Ok(self.input.point(index).ok_or_else(invariant)?.0.map(Into::into))
    }

    /// 游走归属和实际后继约束边次序，首次回环约束各游走内的唯一性。
    fn visit_edges<'a>(
        &'a self, cancel: CancellationToken<'_>, mut visit: impl FnMut(ProjectionEdge<'a>) -> Result<()>,
    ) -> Result<()> {
        for id in 0..self.input.walk_count() {
            observe(cancel)?;
            let walk = self.input.walk(id).ok_or_else(invariant)?;
            let start = walk.edge(0).ok_or_else(invariant)?;
            for (position, edge_id) in walk.edges().enumerate() {
                observe(cancel)?;
                let edge = self.input.edge(edge_id).ok_or_else(invariant)?;
                let successor = walk.edge(position + 1).unwrap_or(start);
                if edge.walk != id || (position != 0 && edge_id == start) || edge.successor != successor {
                    return Err(invariant());
                }
                visit(project_edge(&edge, edge.endpoints))?;
            }
        }
        Ok(())
    }
}

pub(super) fn project_edge<'a>(edge: &PublishedRegionEdge<'a>, endpoints: [usize; 2]) -> ProjectionEdge<'a> {
    let (terms, direction) = match edge.geometry {
        PublishedRegionGeometry::Segment { a, b, c } => ([a, b, c], None),
        PublishedRegionGeometry::Arc { h, k, radius_squared, direction } =>
            ([h, k, radius_squared], Some(direction)),
    };
    ProjectionEdge { coefficients: terms.map(Into::into), endpoints, direction }
}

fn outside_segment_domain() -> Error {
    Error { code: ErrorCode::ContractMismatch, stage: Some(ErrorStage::InputValidation), input_index: None }
}
