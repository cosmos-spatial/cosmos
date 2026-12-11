use super::super::{RegionCoordinate, RegionRational, payload::Directory};
use crate::error::{rejected, require};
use cosmos_foundation::Result;
use cosmos_memory::SharedBuffer;

/// 冻结后从结果独立借出的精确参数帧。
pub struct LineProjectionFrameView<'a> {
    pub origin: [RegionRational<'a>; 2],
    pub direction: [RegionRational<'a>; 2],
}

/// 投影参数 t 的非空闭区间。两端相同表示未被非零段覆盖的单点。
pub struct ProjectedInterval<'a> {
    pub start: RegionCoordinate<'a>,
    pub end: RegionCoordinate<'a>,
    pub is_point: bool,
}

/// 单次调用的实际受控账目。原几何构造与成功结果的后续消费由调用方另计。
#[derive(Clone, Copy, Debug)]
pub struct LineProjectionCost {
    pub borrowed_bytes: u64,
    pub peak_controlled_bytes: u64,
    pub result_allocation_bytes: u64,
    pub projected_edge_count: usize,
}

/// 按 t 严格递增、自持的精确闭区间集。相邻记录不重叠也不相接。
/// 原几何、参数及工作区释放后，仍可读取全部有理幅值和实根式。
/// `t` 是仿射参数。与锚的有向距离为 `t·√(d·d)`。
pub struct PublishedLineProjection {
    pub(super) words: SharedBuffer<u32>,
    pub(super) count: usize,
}

impl PublishedLineProjection {
    /// 冻结的完整载荷与共享控制的实际费用。
    pub fn allocation_bytes(&self) -> u64 { self.words.allocation_bytes() }

    pub fn is_empty(&self) -> bool { self.count == 0 }
    pub fn interval_count(&self) -> usize { self.count }

    /// 读取完整有理帧及精确分量。O(1)，借用当前结果，无分配。
    pub fn frame(&self) -> Result<LineProjectionFrameView<'_>> {
        Output { words: self.words.as_slice(), count: self.count }.frame()
    }

    /// 读取包括孤点在内的第 index 个闭区间。越界返回 `None`。
    pub fn interval(&self, index: usize) -> Option<ProjectedInterval<'_>> {
        Output { words: self.words.as_slice(), count: self.count }.interval(index).ok()
    }
}

pub(super) struct Output<'a> {
    pub(super) words: &'a [u32],
    pub(super) count: usize,
}

impl<'a> Output<'a> {
    pub(super) fn directory(&self) -> Directory<'a> {
        Directory { count: self.count + 1, words: self.words }
    }

    pub(super) fn frame(&self) -> Result<LineProjectionFrameView<'a>> {
        let mut row = self.directory().record(0)?;
        let origin = [row.rational()?, row.rational()?];
        let direction = [row.rational()?, row.rational()?];
        row.finish()?;
        Ok(LineProjectionFrameView { origin, direction })
    }

    pub(super) fn interval(&self, index: usize) -> Result<ProjectedInterval<'a>> {
        require(index < self.count)?;
        let mut row = self.directory().record(index + 1)?;
        let is_point = match row.word()? { 0 => false, 1 => true, _ => return Err(rejected()) };
        let start = row.coordinate()?;
        let end = row.coordinate()?;
        row.finish()?;
        Ok(ProjectedInterval { start, end, is_point })
    }
}
