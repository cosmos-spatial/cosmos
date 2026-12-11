//! 已检规范有向边的借用键与几何全序。

mod line_order;
mod width;

use super::{CanonicalRegionBoundary, RegionBoundaryGeometry};
use crate::storage::{capacity_error, invariant_error, observe, slot};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{ArcDirection, CanonicalCarrier, FragmentIntersectionPoint, SupportPredicates};
use cosmos_memory::BufferLayout;
use cosmos_numeric::{QuadraticComparisonCapacity, quadratic_comparison_capacity};
use core::cmp::Ordering;
use line_order::LineOrderCapacity;
pub use line_order::LineOrderCapacity as CanonicalLineComparison;
pub(crate) use width::point_bits;

/// 规范 01 §4.10 的精确有向边键，只能由已检规范分割借出。
/// 载体、不同的有序端点和圆弧方向来自同一条边。键借原精确几何，独占暂存可单独复用。
pub struct CanonicalRegionBoundaryEdgeKey<'r, 's, 'a, 'n, 'd> {
    geometry: RegionBoundaryGeometry<'a, 'n, 'd>,
    endpoints: [FragmentIntersectionPoint<'r, 's, 'a, 'n, 'd>; 2],
}

impl<'s, 'a, 'n, 'd> CanonicalRegionBoundary<'_, '_, '_, '_, 's, '_, '_, 'a, 'n, 'd, '_> {
    /// 借出指定规范边的几何键，越界返回 `None`。O(1) 时间/空间，无分配。
    pub fn edge_key(&self, edge: usize) -> Option<CanonicalRegionBoundaryEdgeKey<'_, 's, 'a, 'n, 'd>> {
        let edge = self.edge(edge)?;
        let [start, end] = edge.endpoints;
        Some(CanonicalRegionBoundaryEdgeKey {
            geometry: edge.geometry,
            endpoints: [self.point(start)?, self.point(end)?],
        })
    }
}

struct ComparisonCapacity {
    quadratic: QuadraticComparisonCapacity,
    line: Option<LineOrderCapacity>,
}

impl ComparisonCapacity {
    fn workspace_words(&self) -> usize {
        let point_words = self.quadratic.amplitude_layout().capacity();
        point_words.max(self.line.as_ref().map_or(0, LineOrderCapacity::workspace_words))
    }
}

impl CanonicalRegionBoundaryEdgeKey<'_, '_, '_, '_, '_> {
    /// @brief 规划两键比较使用的已初始化 `u32` 工作区，混合边型需要零槽。
    /// @pre 两键采用相同坐标系、单位与规范规则，可来自不同批次。
    /// @return 从两侧实际有理分量的位长取上界，布局与实参交换顺序无关。
    /// @complexity 固定数量的幅值描述读取，O(1) 时间/控制空间，无分配或写入。
    pub fn comparison_workspace_layout(
        &self,
        other: &CanonicalRegionBoundaryEdgeKey<'_, '_, '_, '_, '_>,
        cancel: CancellationToken<'_>,
    ) -> Result<BufferLayout<u32>> {
        observe(cancel)?;
        let words = if self.kind_order(other) == Ordering::Equal {
            self.comparison_capacity(other)?.workspace_words()
        } else {
            0
        };
        BufferLayout::for_capacity(slot(words)?)
    }

    /// @brief 依次比较类型、精确载体、起点、终点和适用的圆弧方向。
    /// 线段先于圆弧；点按真实坐标先横后纵；相同圆与有序端点下顺时针在先。
    /// @pre 坐标系、单位与规范规则相同，工作区按本对键的布局准备并独占借用。
    /// @return `Equal` 表示同一精确有向边。取消优先；短区写前拒绝；执行错误原传。
    /// @complexity L 为两键有理分子、分母的最大位长，O(L³) 时间和 O(L) 位暂存。
    /// @thread_safety 无分配或共享写入。键可共享读取，工作区在返回后即可重借。
    pub fn compare(
        &self,
        other: &CanonicalRegionBoundaryEdgeKey<'_, '_, '_, '_, '_>,
        workspace: &mut [u32],
        cancel: CancellationToken<'_>,
    ) -> Result<Ordering> {
        observe(cancel)?;
        let kind_order = self.kind_order(other);
        if kind_order != Ordering::Equal {
            return Ok(kind_order);
        }
        let plan = self.comparison_capacity(other)?;
        let workspace = workspace.get_mut(..plan.workspace_words()).ok_or_else(capacity_error)?;
        use RegionBoundaryGeometry::{Arc, Segment};
        let carrier = match (self.geometry, other.geometry) {
            (Segment(left), Segment(right)) => {
                let line = plan.line.as_ref().ok_or_else(invariant_error)?;
                line_order::compare(left, right, workspace, line, cancel)?
            }
            (Arc { circle: left, .. }, Arc { circle: right, .. }) => {
                let mut cmp = SupportPredicates::new(workspace, &plan.quadratic, cancel)?;
                cmp.carriers(CanonicalCarrier::Circle(left), CanonicalCarrier::Circle(right))?
            }
            _ => return Err(invariant_error()),
        };
        if carrier != Ordering::Equal {
            return Ok(carrier);
        }
        let mut cmp = SupportPredicates::new(workspace, &plan.quadratic, cancel)?;
        for (left, right) in self.endpoints.iter().zip(&other.endpoints) {
            let order = cmp.refined_points(left, right)?;
            if order != Ordering::Equal {
                return Ok(order);
            }
        }
        use ArcDirection::{Clockwise as CW, Counterclockwise as CCW};
        Ok(match (self.geometry, other.geometry) {
            (Arc { direction: CW, .. }, Arc { direction: CCW, .. }) => Ordering::Less,
            (Arc { direction: CCW, .. }, Arc { direction: CW, .. }) => Ordering::Greater,
            _ => Ordering::Equal,
        })
    }

    fn kind_order(&self, other: &CanonicalRegionBoundaryEdgeKey<'_, '_, '_, '_, '_>) -> Ordering {
        use RegionBoundaryGeometry::{Arc, Segment};
        match (self.geometry, other.geometry) {
            (Segment(_), Arc { .. }) => Ordering::Less,
            (Arc { .. }, Segment(_)) => Ordering::Greater,
            (Segment(_), Segment(_)) | (Arc { .. }, Arc { .. }) => Ordering::Equal,
        }
    }

    fn comparison_capacity(&self, other: &CanonicalRegionBoundaryEdgeKey<'_, '_, '_, '_, '_>) -> Result<ComparisonCapacity> {
        use RegionBoundaryGeometry::{Arc, Segment};
        let endpoint_bits = self.endpoints.iter().map(point_bits).max().unwrap_or(1)
            .max(other.endpoints.iter().map(point_bits).max().unwrap_or(1));
        let (bits, line) = match (self.geometry, other.geometry) {
            (Segment(left), Segment(right)) => {
                let line_bits = width::rational_triple_bits([left.a, left.b, left.c])
                    .max(width::rational_triple_bits([right.a, right.b, right.c]));
                (endpoint_bits, Some(LineOrderCapacity::new(line_bits)?))
            }
            (Arc { circle: left, .. }, Arc { circle: right, .. }) => {
                let circle_bits = width::rational_triple_bits([left.h, left.k, left.radius_squared])
                    .max(width::rational_triple_bits([right.h, right.k, right.radius_squared]));
                (endpoint_bits.max(circle_bits), None)
            }
            _ => return Err(invariant_error()),
        };
        Ok(ComparisonCapacity { quadratic: quadratic_comparison_capacity(bits)?, line })
    }
}
