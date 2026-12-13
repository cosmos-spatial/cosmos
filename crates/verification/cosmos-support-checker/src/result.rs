use crate::{SupportCarrier, SupportEdge, SupportPoint, SupportSubinterval, error::observe};
use crate::payload::{Payload, Shape};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_intersection::{ArcDirection, ContourClosure, FragmentInputLimbs};
use cosmos_memory::SharedBuffer;

/// 独立核验后形成的只读规范支撑，拥有全部几何幅值、闭片段及来源关联。
/// 移动结果只转交同一份存储。结果及其视图没有原轮廓或调用账目的借用。
pub struct PublishedSupport {
    words: SharedBuffer<u32>,
    shape: Shape,
}

impl PublishedSupport {
    /// 增持同一不可变几何及来源载荷，供同域拓扑结果保留原目录。
    pub fn try_retain(&self) -> Result<Self> {
        Ok(Self { words: self.words.try_clone()?, shape: self.shape })
    }

    pub(crate) fn new(words: SharedBuffer<u32>, shape: Shape) -> Self {
        Self { words, shape }
    }

    pub(crate) fn payload(&self) -> Payload<'_> { Payload { shape: self.shape, words: self.words.as_slice() } }

    pub fn point_count(&self) -> usize { self.shape.points }
    pub fn edge_count(&self) -> usize { self.shape.edges }
    pub fn source_count(&self) -> usize { self.shape.sources }
    pub fn contour_count(&self) -> usize { self.shape.contours }

    /// 冻结载荷、共享控制块与承载该借用的发布对象占用。
    pub fn borrowed_bytes(&self) -> Result<u64> {
        self.words.allocation_bytes().checked_add(core::mem::size_of::<Self>() as u64)
            .ok_or_else(crate::error::overflow)
    }

    /// 返回冻结载荷和共享控制的实际计量区间。发布对象由下游另行计量。
    pub fn borrowed_allocation_ranges(&self) -> Result<[[usize; 2]; 2]> {
        self.words.borrowed_allocation_ranges()
    }

    /// 供同步下游调用去重实际借用字节。只提供核算区间，不提供载荷读写能力。
    pub fn borrowed_word_addresses(&self) -> Result<[usize; 2]> {
        let words = self.words.as_slice();
        let first = words.as_ptr() as usize;
        let end = first.checked_add(core::mem::size_of_val(words)).ok_or_else(crate::error::overflow)?;
        Ok([first, end])
    }

    /// O(1) 读取已核轮廓的连续展平来源范围，越界返回 None。
    /// 每条轮廓非空，后一轮廓的首号或来源总数正好是本轮廓的尾后号。
    pub fn contour_source_range(&self, index: usize) -> Option<core::ops::Range<usize>> {
        let data = self.payload();
        let (first, _) = data.contour(index).ok()?;
        let next = index.checked_add(1)?;
        let end = if next == self.contour_count() { self.source_count() } else { data.contour(next).ok()?.0 };
        Some(first..end)
    }

    /// 将展平来源定位到原轮廓和片段，并按原开闭合同读邻接。O(log C)，C 为轮廓数。
    pub fn source(&self, index: usize) -> Option<PublishedSource> {
        if index >= self.shape.sources { return None; }
        let payload = self.payload();
        let header = payload.words.get(..self.shape.contours * 2)?;
        let mut lower = 0;
        let mut upper = self.shape.contours;
        while lower < upper {
            let mid = lower + (upper - lower) / 2;
            if header[2 * mid] as usize <= index { lower = mid + 1; } else { upper = mid; }
        }
        let contour = lower.checked_sub(1)?;
        let (first, closed) = payload.contour(contour).ok()?;
        let end = header.get(2 * lower).map_or(self.shape.sources, |first| *first as usize);
        let previous = if index != first { Some(index - 1) } else { closed.then_some(end - 1) };
        let next = if index + 1 != end { Some(index + 1) } else { closed.then_some(first) };
        let closure = if closed { ContourClosure::Closed } else { ContourClosure::Open };
        Some(PublishedSource { contour, fragment: index - first, closure, previous, next })
    }

    /// 按精确 (x,y) 字典序读取必要点。O(1)，越界返回 None。
    pub fn point(&self, index: usize) -> Option<SupportPoint<'_>> {
        self.payload().point(index).ok()
    }

    /// 读取有序闭片段的载体和必要点索引。O(1)，越界返回 None。
    pub fn edge(&self, index: usize) -> Option<SupportEdge<'_>> {
        self.payload().edge(index).ok()
    }

    /// 以本结果中的边号借出普通闭片段求交所需的完整幅值。O(1)，无分配。
    /// 圆边沿规范逆时针方向，直线端点保持规范顺序。取消优先于边号检查。
    /// 越界返回 `ResultIndexOutOfRange`，成功只借本结果。
    pub fn edge_input(&self, index: usize, cancel: CancellationToken<'_>) -> Result<FragmentInputLimbs<'_>> {
        observe(cancel)?;
        if index >= self.edge_count() {
            return Err(Error::new(ErrorCode::ResultIndexOutOfRange));
        }
        let data = self.payload();
        let edge = data.edge(index)?;
        let [start, end] = edge.endpoints;
        let endpoints = [data.point(start)?, data.point(end)?].map(|point| point.0.map(Into::into));
        let (terms, arc_direction) = match edge.carrier {
            SupportCarrier::Line { a, b, c } => ([a, b, c], None),
            SupportCarrier::Circle { h, k, radius_squared } =>
                ([h, k, radius_squared], Some(ArcDirection::Counterclockwise)),
        };
        Ok(FragmentInputLimbs { coefficients: terms.map(Into::into), endpoints, arc_direction })
    }

    /// 读取指定边上的闭子区间及其有向来源。O(1)，任一索引越界返回 None。
    pub fn subinterval(&self, edge: usize, index: usize) -> Option<SupportSubinterval<'_>> {
        let edge = self.payload().edge(edge).ok()?;
        if index >= edge.piece_count {
            return None;
        }
        self.payload().piece(edge.first_piece + index).ok()
    }
}

/// 本次提交内的原始出现位置，邻接仍使用同一展平来源编号。
pub struct PublishedSource {
    pub contour: usize,
    pub fragment: usize,
    pub closure: ContourClosure,
    pub previous: Option<usize>,
    pub next: Option<usize>,
}
