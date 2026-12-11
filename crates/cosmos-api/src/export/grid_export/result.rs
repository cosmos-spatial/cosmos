use super::{Grid, GridCurve, GridEdge, GridPoint, GridPointSource, GridRegionSide,
    GridWireSubinterval, capacity};
use crate::{ArcDirection, ContourClosure, RegionComponentKind, Result, SourceDirection, WireSource};
use cosmos_memory::SharedBuffer;
use core::ops::Range;

pub(super) const ABSENT: u64 = u64::MAX;

/// 真实闭游走的首边和边数。沿边的 successor 访问同一游走，保留已发布的方向。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GridWalk {
    pub first_edge: usize,
    pub edge_count: usize,
    pub left_component: Option<usize>,
}

/// 普通区域的精确分量。材料内部的成员是游走，孔和无界补集的成员是边。
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GridComponent {
    pub kind: RegionComponentKind,
    pub members: Range<usize>,
}

/// 自持的网格投影。原精确结果及其工作区可先释放。
pub struct GridExport {
    grid: Grid,
    words: Option<SharedBuffer<u64>>,
    layout: Layout,
}

impl GridExport {
    pub(super) fn new(grid: Grid, words: Option<SharedBuffer<u64>>, layout: Layout) -> Self {
        Self { grid, words, layout }
    }

    pub fn grid(&self) -> Grid { self.grid }
    pub fn point_count(&self) -> usize { self.layout.points.count }
    pub fn edge_count(&self) -> usize { self.layout.edges.count }
    pub fn walk_count(&self) -> usize { self.layout.walks.count }

    /// 普通 Region 可读取原始分量目录。一般代数材料提供有向游走。
    pub fn has_region_components(&self) -> bool { self.layout.has_region_components }
    pub fn component_count(&self) -> usize { self.layout.components.count }
    pub fn component_member_count(&self) -> usize { self.layout.members.count }
    pub fn wire_source_count(&self) -> usize { self.layout.sources.count }
    pub fn wire_subinterval_count(&self) -> usize { self.layout.subintervals.count }
    pub fn wire_claim_count(&self) -> usize { self.layout.claims.count }
    pub fn is_empty(&self) -> bool { self.point_count() == 0 && self.edge_count() == 0 }

    pub(crate) fn allocation_bytes(&self) -> u64 {
        self.words.as_ref().map_or(0, SharedBuffer::allocation_bytes)
    }

    /// 读取稳定编号处的点。编号属于当前导出，O(1)。
    pub fn point(&self, index: usize) -> Option<GridPoint> {
        let [x, y, exact, merged, tag, a, b, c] = self.layout.points.read(self.words(), index)?;
        let source = match tag {
            0 => GridPointSource::Point(a as usize),
            1 => GridPointSource::EdgeEndpoint { edge: a as usize, end: b as usize },
            2 => GridPointSource::WireSubintervalEndpoint { edge: a as usize, subinterval: b as usize, end: c as usize },
            _ => return None,
        };
        Some(GridPoint { grid: [x as i64, y as i64], source, exact_point: exact as usize, merged: merged != 0 })
    }

    /// 按格号查全部出现，O(log N) 建立迭代器，每项 O(1)，包含同一真点的重复出现。
    pub fn points_at(&self, grid: [i64; 2]) -> impl ExactSizeIterator<Item = usize> + '_ {
        let ids = self.layout.order.items(self.words());
        let key = |&id: &u64| self.point(id as usize).expect("已冻结的网格目录").grid;
        let start = ids.partition_point(|id| key(id) < grid);
        let end = ids.partition_point(|id| key(id) <= grid);
        ids[start..end].iter().map(|&id| id as usize)
    }

    /// O(1) 读取与精确输入同编号的边，端点按原边方向排列。
    pub fn edge(&self, index: usize) -> Option<GridEdge> {
        let [a, b, x, y, radius, kind, flags, walk, successor, left, right, first, count] =
            self.layout.edges.read(self.words(), index)?;
        let curve = match kind {
            0 => GridCurve::Segment,
            1 | 2 => GridCurve::Arc {
                center: [x as i64, y as i64], radius: radius as i64,
                direction: if kind == 1 { ArcDirection::Counterclockwise } else { ArcDirection::Clockwise },
                full_circle: flags & 2 != 0,
                circle_compatible: flags & 4 != 0,
            },
            _ => return None,
        };
        Some(GridEdge {
            endpoints: [a as usize, b as usize], curve, collapsed: flags & 1 != 0,
            walk: optional(walk), successor: optional(successor),
            region_side: optional(left).zip(optional(right)).map(|(left, right)| GridRegionSide { left, right }),
            wire_subintervals: first as usize..(first + count) as usize,
        })
    }

    pub fn walk(&self, index: usize) -> Option<GridWalk> {
        let [first, count, left] = self.layout.walks.read(self.words(), index)?;
        Some(GridWalk { first_edge: first as usize, edge_count: count as usize, left_component: optional(left) })
    }

    pub fn component(&self, index: usize) -> Option<GridComponent> {
        let [kind, first, count] = self.layout.components.read(self.words(), index)?;
        let kind = match kind {
            0 => RegionComponentKind::Interior,
            1 => RegionComponentKind::Exterior,
            2 => RegionComponentKind::Hole,
            _ => return None,
        };
        Some(GridComponent { kind, members: first as usize..(first + count) as usize })
    }

    pub fn component_member(&self, index: usize) -> Option<usize> {
        Some(self.layout.members.read(self.words(), index)?[0] as usize)
    }

    pub fn wire_subinterval(&self, index: usize) -> Option<GridWireSubinterval> {
        let [edge, subinterval, a, b, first, count] = self.layout.subintervals.read(self.words(), index)?;
        Some(GridWireSubinterval {
            edge: edge as usize, subinterval: subinterval as usize,
            endpoints: [a as usize, b as usize], claims: first as usize..(first + count) as usize,
        })
    }

    pub fn wire_claim(&self, index: usize) -> Option<(usize, SourceDirection)> {
        let [source, direction] = self.layout.claims.read(self.words(), index)?;
        Some((source as usize, if direction == 0 { SourceDirection::Forward } else { SourceDirection::Reverse }))
    }

    pub fn wire_source(&self, index: usize) -> Option<WireSource> {
        let [contour, fragment, closed, previous, next] = self.layout.sources.read(self.words(), index)?;
        Some(WireSource {
            contour: contour as usize, fragment: fragment as usize,
            closure: if closed == 0 { ContourClosure::Open } else { ContourClosure::Closed },
            previous: optional(previous), next: optional(next),
        })
    }

    fn words(&self) -> &[u64] { self.words.as_ref().map_or(&[], SharedBuffer::as_slice) }
}

fn optional(value: u64) -> Option<usize> { (value != ABSENT).then_some(value as usize) }

/// 固定行字宽，所有连续区间在申请前检查。返回后的切片只借冻结区。
#[derive(Clone, Copy)]
pub(super) struct Table<const N: usize> {
    start: usize,
    pub(super) count: usize,
}

impl<const N: usize> Table<N> {
    fn new(start: &mut usize, count: usize) -> Result<Self> {
        let table = Self { start: *start, count };
        *start = count.checked_mul(N).and_then(|n| n.checked_add(*start)).ok_or_else(capacity)?;
        Ok(table)
    }

    fn read(self, words: &[u64], index: usize) -> Option<[u64; N]> {
        (index < self.count).then(|| words[self.start + index * N..][..N].try_into().unwrap())
    }

    pub(super) fn row(self, words: &mut [u64], index: usize) -> &mut [u64; N] {
        assert!(index < self.count);
        (&mut words[self.start + index * N..][..N]).try_into().unwrap()
    }

    fn items(self, words: &[u64]) -> &[u64] { &words[self.start..self.start + self.count * N] }
}

#[derive(Clone, Copy)]
pub(super) struct Layout {
    pub(super) points: Table<8>,
    pub(super) order: Table<1>,
    pub(super) edges: Table<13>,
    pub(super) walks: Table<3>,
    pub(super) components: Table<3>,
    pub(super) members: Table<1>,
    pub(super) subintervals: Table<6>,
    pub(super) claims: Table<2>,
    pub(super) sources: Table<5>,
    pub(super) total: usize,
    pub(super) has_region_components: bool,
}

impl Layout {
    pub(super) fn new([points, edges, walks, components, members, subintervals, claims, sources]: [usize; 8],
        has_region_components: bool) -> Result<Self> {
        let total = &mut 0usize;
        Ok(Self {
            points: Table::new(total, points)?, order: Table::new(total, points)?,
            edges: Table::new(total, edges)?, walks: Table::new(total, walks)?,
            components: Table::new(total, components)?, members: Table::new(total, members)?,
            subintervals: Table::new(total, subintervals)?, claims: Table::new(total, claims)?,
            sources: Table::new(total, sources)?, total: *total, has_region_components,
        })
    }
}
