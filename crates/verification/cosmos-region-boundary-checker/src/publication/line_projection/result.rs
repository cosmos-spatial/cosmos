use super::super::{RegionCoordinate, RegionRational, payload::Directory};
use crate::error::{capacity_error, observe_at, rejected, require};
use cosmos_foundation::{CancellationToken, ErrorStage, Result};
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

/// 外包范围内的极大未占用开区间 (start, end)。两端均为相邻占用的真实参数。
/// 幅值只借自同一投影，不包含范围外的无界部分。
pub struct ProjectionGap<'a> {
    pub start: RegionCoordinate<'a>,
    pub end: RegionCoordinate<'a>,
}

/// 单次调用的实际受控账目。原几何构造与成功结果的后续消费由调用方另计。
#[derive(Clone, Copy, Debug)]
pub struct LineProjectionCost {
    pub borrowed_bytes: u64,
    pub peak_controlled_bytes: u64,
    pub result_allocation_bytes: u64,
    /// 参与投影的实际闭边数。单独输入的点不构成边。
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

    /// 最小闭包围区间，含内部净空。空投影返回 None。
    /// 只读已核首尾行，O(1) 目录访问。端点借自本投影，无分配或舍入。
    pub fn extent(&self) -> Option<ProjectedInterval<'_>> {
        let last = self.count.checked_sub(1)?;
        let first = self.interval(0)?;
        if last == 0 { return Some(first); }
        // 多行之间有严格间隙，故即使首尾两行都是单点，外包也有正长。
        Some(ProjectedInterval { start: first.start, end: self.interval(last)?.end, is_point: false })
    }

    /// 每对相邻记录恰有一个非空开间。零行和一行都没有内部净空。
    pub fn gap_count(&self) -> usize { self.count.saturating_sub(1) }

    /// 依参数递增次序返回第 index 个内部净空，越界为 None。
    /// 孤点会隔开其两侧的净空。只读借用，O(1) 目录访问，无分配或数值转换。
    pub fn gap(&self, index: usize) -> Option<ProjectionGap<'_>> {
        let next = index.checked_add(1)?;
        if next >= self.count { return None; }
        Some(ProjectionGap { start: self.interval(index)?.end, end: self.interval(next)?.start })
    }

    /// 只计端点，帧由需要在其上运算的调用另计。空集也为算术提供正容量。
    pub(super) fn endpoint_bits(&self, cancel: CancellationToken<'_>) -> Result<u64> {
        let mut words = 1;
        for i in 0..self.interval_count() {
            observe_at(cancel, ErrorStage::ResourceAdmission)?;
            let item = self.interval(i).ok_or_else(rejected)?;
            for v in [item.start, item.end] {
                for r in [Some(v.center()), v.radical().map(|(_, r)| r)].into_iter().flatten() {
                    words = words.max(r.numerator_limbs().len()).max(r.denominator_limbs().len());
                }
            }
        }
        (words as u64).checked_mul(32).ok_or_else(capacity_error)
    }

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
