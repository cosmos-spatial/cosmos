use super::{
    contour_closure::ContourClosure,
    input::ContourInput,
    order::fragment,
    point::EventPointSlot,
    storage::{
        EdgeCoverageSlot, EventEdge, EventSource, PointCoverageSlot, PointPosition, SourceDirection,
    },
};
use crate::{FragmentIntersectionPoint, PrimitiveFragment, QualifiedContours, overlap_preflight::observe};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};

/// 完成的已登记事件与开边。所有索引只在同一次归并的结果中有效。
/// 端点与载体取原输入精确值，构造点借本批幅值。无可从槽单独组装的结果。
pub struct EventMerge<'b, 'o, 'a, 'n, 'd> {
    pub(super) contours: &'b [ContourInput<'a, 'n, 'd>],
    pub(super) original: Option<QualifiedContours<'b, 'a, 'n, 'd>>,
    pub(super) sources: &'b [EventSource],
    pub(super) points: &'b [EventPointSlot<'o, 'a, 'n, 'd>],
    pub(super) order: &'b [usize],
    pub(super) edges: &'b [EventEdge],
    pub(super) point_sources: &'b [PointCoverageSlot],
    pub(super) edge_sources: &'b [EdgeCoverageSlot],
}

impl<'b, 'o, 'a, 'n, 'd> EventMerge<'b, 'o, 'a, 'n, 'd> {
    pub fn point_count(&self) -> usize {
        self.order.len()
    }
    pub fn edge_count(&self) -> usize {
        self.edges.len()
    }
    pub fn source_count(&self) -> usize {
        self.sources.len()
    }

    /// 本批实际存储的顶点覆盖记录数，可用作通读全部顶点来源链的总访问上界。
    pub fn point_source_count(&self) -> usize {
        self.point_sources.len()
    }

    /// 本批实际存储的开边覆盖记录数。只读检查可用作来源链的遍历上界。
    pub fn edge_source_count(&self) -> usize {
        self.edge_sources.len()
    }

    /// 形成该事件批的原轮廓，沿调用方原始顺序。
    pub fn original_contours(&self) -> &'b [ContourInput<'a, 'n, 'd>] {
        self.contours
    }

    /// 已受控原轮廓资格。来自完整候选入口的归并才提供此借用，不证明实际事件完备。
    pub fn qualified_contours(&self) -> Option<QualifiedContours<'b, 'a, 'n, 'd>> { self.original }

    pub(crate) fn circle_carrier_count(&self, cancel: CancellationToken<'_>) -> Result<usize> {
        let mut count = 0;
        for (index, source) in self.sources.iter().enumerate() {
            observe(cancel)?;
            if index == source.carrier
                && matches!(fragment(self.contours, source), PrimitiveFragment::Arc { .. })
            {
                count += 1;
            }
        }
        Ok(count)
    }

    /// 本批原始轮廓的显式开闭语义。
    pub fn contour_closure(&self, contour: usize) -> Option<ContourClosure> {
        self.contours.get(contour).map(|input| input.closure)
    }

    /// 精确字典序顶点，越界返回 None。O(1)。
    pub fn point(&self, point: usize) -> Option<FragmentIntersectionPoint<'_, 'o, 'a, 'n, 'd>> {
        self.points.get(*self.order.get(point)?)?.geometry()
    }

    /// 从同批已校验索引取得原始出现、邻接与定向。
    pub fn source(&self, source: usize) -> Option<EventSourceView> {
        self.sources.get(source).copied().map(EventSourceView)
    }

    /// 原始出现的有向支撑，依同一出现和输入绑定读取。任一索引越界返回 `None`。
    pub fn source_fragment(&self, source: usize) -> Option<PrimitiveFragment<'a, 'n, 'd>> {
        let source = self.sources.get(source)?;
        self.contours.get(source.contour)?.fragments.get(source.fragment).copied()
    }

    /// 取得几何开边的载体代表及沿参考方向的端点。
    /// 对圆弧，两端点间按逆时针到达终点，包括跨切口。
    pub fn edge(&self, edge: usize) -> Option<EventEdgeView> {
        self.edges.get(edge).copied().map(EventEdgeView)
    }

    /// 在该点已登记的各载体上，每个覆盖该点的原始出现恰一次，可区分起点、终点和内部。
    /// 未配对的异载体穿过这个点时，来源可能不全。
    pub fn point_sources(&self, point: usize) -> Option<PointSources<'_>> {
        let next = self.points.get(*self.order.get(point)?)?.head;
        Some(PointSources {
            next,
            links: self.point_sources,
        })
    }

    /// 枚举覆盖该开边的每个原始出现及相对于开边参考方向的遍历方向。
    pub fn edge_sources(&self, edge: usize) -> Option<EdgeSources<'_>> {
        let next = self.edges.get(edge)?.head;
        Some(EdgeSources {
            next,
            links: self.edge_sources,
            sources: self.sources,
        })
    }
}

/// 成功结果内的原始出现视图。全部索引仅在当前结果中有效。
pub struct EventSourceView(EventSource);

impl EventSourceView {
    pub fn contour(&self) -> usize {
        self.0.contour
    }
    pub fn fragment_index(&self) -> usize {
        self.0.fragment
    }
    pub fn previous(&self) -> Option<usize> {
        self.0.previous
    }
    pub fn next(&self) -> Option<usize> {
        self.0.next
    }
    pub fn endpoints(&self) -> [usize; 2] {
        self.0.endpoints
    }
    pub fn direction(&self) -> SourceDirection {
        self.0.direction
    }
}

/// 成功结果内的一条几何开边。载体由同批原始出现给出。
pub struct EventEdgeView(EventEdge);

impl EventEdgeView {
    /// 供读取真实载体的代表源编号；其自己的片段区间可以不覆盖该边。
    pub fn carrier_source(&self) -> usize {
        self.0.carrier
    }
    pub fn endpoints(&self) -> [usize; 2] {
        self.0.endpoints
    }
}

/// 顶点来源迭代器，每次 O(1)。枚举次序不属于几何合同。
pub struct PointSources<'b> {
    next: Option<usize>,
    links: &'b [PointCoverageSlot],
}

impl PointSources<'_> {
    /// 检查未认证候选的单条链接，区分合法链尾与越界链接。O(1)。
    /// 调用方核对来源域，并以本批顶点覆盖记录数限制全部链的总访问量。
    pub fn checked_next(&mut self) -> Result<Option<(usize, PointPosition)>> {
        let Some(next) = self.next else { return Ok(None); };
        let link = self.links.get(next).ok_or_else(|| Error::new(ErrorCode::CandidateRejected))?;
        self.next = link.next;
        Ok(Some((link.source, link.position)))
    }
}

impl Iterator for PointSources<'_> {
    type Item = (usize, PointPosition);

    fn next(&mut self) -> Option<Self::Item> {
        let link = &self.links[self.next?];
        self.next = link.next;
        Some((link.source, link.position))
    }
}

/// 开边来源迭代器，每次 O(1)。枚举次序不属于几何合同。
pub struct EdgeSources<'b> {
    next: Option<usize>,
    links: &'b [EdgeCoverageSlot],
    sources: &'b [EventSource],
}

impl EdgeSources<'_> {
    /// 检查不可信候选的单条链接，区分合法链尾和越界的来源或链接。
    /// O(1)。调用方以本批开边覆盖记录数约束链的总访问量。
    pub fn checked_next(&mut self) -> Result<Option<(usize, SourceDirection)>> {
        let Some(next) = self.next else { return Ok(None); };
        let rejected = || Error::new(ErrorCode::CandidateRejected);
        let link = self.links.get(next).ok_or_else(rejected)?;
        let source = self.sources.get(link.source).ok_or_else(rejected)?;
        self.next = link.next;
        Ok(Some((link.source, source.direction)))
    }
}

impl Iterator for EdgeSources<'_> {
    type Item = (usize, SourceDirection);

    fn next(&mut self) -> Option<Self::Item> {
        let link = &self.links[self.next?];
        self.next = link.next;
        Some((link.source, self.sources[link.source].direction))
    }
}
