use super::{PublishedRegionGeometry, RegionPoint, payload::Payload, shape::Shape};
use crate::error::observe;
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_intersection::FragmentInputLimbs;
use cosmos_memory::SharedBuffer;
use cosmos_region_boundary::RegionComponentKind;

/// 已检查并提交的库内只读 Region。移动或释放结果不访问源输入、排列、工作区或账目。
pub struct PublishedRegion {
    words: SharedBuffer<u32>,
    shape: Shape,
}

impl PublishedRegion {
    pub(super) fn new(words: SharedBuffer<u32>, shape: Shape) -> Self { Self { words, shape } }

    pub(super) fn payload(&self) -> Payload<'_> { Payload { shape: self.shape, words: self.words.as_slice() } }

    pub fn point_count(&self) -> usize { self.shape.points }
    pub fn edge_count(&self) -> usize { self.shape.edges }
    pub fn walk_count(&self) -> usize { self.shape.walks }
    pub fn component_count(&self) -> usize { self.shape.components }

    /// 返回已发布载荷与拥有者的完整受控借用费用。
    pub fn borrowed_bytes(&self) -> Result<u64> {
        self.words.allocation_bytes().checked_add(core::mem::size_of::<Self>() as u64)
            .ok_or_else(crate::error::capacity_error)
    }

    /// 量测计入完整冻结载荷及共享控制，句柄由调用者另行计量。
    pub fn borrowed_allocation_ranges(&self) -> Result<[[usize; 2]; 2]> {
        self.words.borrowed_allocation_ranges()
    }

    /// 增持同一不可变原料，供已检外扩结果保留其可复用的构造依据。
    pub(crate) fn try_retain(&self) -> Result<Self> {
        Ok(Self { words: self.words.try_clone()?, shape: self.shape })
    }

    pub(crate) fn shares_geometry(&self, other: &Self) -> bool {
        !self.words.is_empty() && core::ptr::eq(self.words.as_slice(), other.words.as_slice())
    }

    /// 只用于同步调用中去重与独立坐标视图重叠的借用字节。
    pub(crate) fn borrowed_word_addresses(&self) -> Result<[usize; 2]> {
        let words = self.words.as_slice();
        let start = words.as_ptr() as usize;
        let end = start.checked_add(core::mem::size_of_val(words)).ok_or_else(crate::error::capacity_error)?;
        Ok([start, end])
    }

    /// 冻结直线段域准入。在动态投影前扫描载体和坐标标签，保留域错误的既有优先序。
    /// O(E+P) 次目录读取和 O(1) 控制，无幅值运算或分配，每个记录观察取消。
    pub(crate) fn is_segment_domain(&self, cancel: CancellationToken<'_>) -> Result<bool> {
        observe(cancel)?;
        let payload = self.payload();
        for edge in 0..self.edge_count() {
            observe(cancel)?;
            if !payload.edge_is_segment(edge)? { return Ok(false); }
        }
        for point in 0..self.point_count() {
            observe(cancel)?;
            if !payload.point_is_rational(point)? { return Ok(false); }
        }
        Ok(true)
    }

    /// 按稳定点号借出完整精确坐标。O(1)，越界返回 `None`。
    pub fn point(&self, index: usize) -> Option<RegionPoint<'_>> { self.payload().point(index).ok() }

    /// 按稳定边号读取精确载体、边端、后继、游走和两侧分量。O(1)，越界返回 `None`。
    pub fn edge(&self, index: usize) -> Option<PublishedRegionEdge<'_>> { self.payload().edge(index).ok() }

    /// 以本结果的稳定边号借出普通闭片段求交所需的完整幅值。O(1)，无分配。
    /// 圆弧保留游走中的端点顺序与真实方向。取消优先于边号检查。
    /// 越界返回 `ResultIndexOutOfRange`，成功只借本结果。
    pub fn edge_input(&self, index: usize, cancel: CancellationToken<'_>) -> Result<FragmentInputLimbs<'_>> {
        observe(cancel)?;
        if index >= self.edge_count() {
            return Err(Error::new(ErrorCode::ResultIndexOutOfRange));
        }
        let data = self.payload();
        let edge = data.edge(index)?;
        let [start, end] = edge.endpoints;
        Ok(edge.geometry.fragment_input([data.point(start)?, data.point(end)?]))
    }

    /// 按稳定游走号读取左分量与从规范起点开始的成员。O(1)，越界返回 `None`。
    pub fn walk(&self, index: usize) -> Option<PublishedRegionWalk<'_>> { self.payload().walk(index).ok() }

    /// 按稳定分量号读取种类与成员。编号 0 始终是唯一无界外部。O(1)，越界返回 `None`。
    pub fn component(&self, index: usize) -> Option<PublishedRegionComponent<'_>> {
        self.payload().component(index).ok()
    }
}

/// 端点按真实遍历方向排列，全部引用限于该结果的对应稳定编号域。
pub struct PublishedRegionEdge<'a> {
    pub geometry: PublishedRegionGeometry<'a>,
    pub endpoints: [usize; 2],
    pub walk: usize,
    pub successor: usize,
    pub left_component: usize,
    pub right_component: usize,
}

/// 同一闭合游走的左分量与按规范起点组织的稳定边号。
pub struct PublishedRegionWalk<'a> {
    pub left_component: usize,
    pub(super) edges: &'a [u32],
}

impl PublishedRegionWalk<'_> {
    pub fn edge_count(&self) -> usize { self.edges.len() }
    pub fn edge(&self, position: usize) -> Option<usize> { self.edges.get(position).map(|&edge| edge as usize) }
    pub fn edges(&self) -> impl ExactSizeIterator<Item = usize> + '_ { self.edges.iter().map(|&edge| edge as usize) }
}

/// 内部分量的成员是左邻游走，孔与外部的成员是右邻边。成员均保持原稳定顺序。
pub struct PublishedRegionComponent<'a> {
    pub kind: RegionComponentKind,
    pub(super) members: &'a [u32],
}

impl PublishedRegionComponent<'_> {
    pub fn member_count(&self) -> usize { self.members.len() }
    pub fn member(&self, position: usize) -> Option<usize> { self.members.get(position).map(|&member| member as usize) }
    pub fn members(&self) -> impl ExactSizeIterator<Item = usize> + '_ { self.members.iter().map(|&member| member as usize) }
}
