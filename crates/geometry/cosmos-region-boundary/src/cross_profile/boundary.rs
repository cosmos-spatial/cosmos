use super::{Band, Curve, ProfileSide};
use crate::{storage::{capacity_error, observe}, window_clip::{ClipRational as Q, ClipX}};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_numeric::QuadraticBranch::{Negative, Positive};
use core::cmp::Ordering;

/// 精确点 (x, 轴坐标 ± sqrt(深度))。同 x 的所有点来自一个已隔离的同轴壳对，
/// 因而比较时正半轴按平方深度递增，负半轴反序。
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Vertex {
    pub x: Q,
    pub axis: Q,
    pub depth: Q,
    pub side: i8,
}

impl Vertex {
    pub fn coordinates(self) -> Option<[ClipX; 2]> {
        let y = ClipX::root(self.axis, self.depth, if self.side < 0 { Negative } else { Positive })?;
        Some([ClipX::rational(self.x), y])
    }
}

impl Ord for Vertex {
    fn cmp(&self, other: &Self) -> Ordering {
        self.x.cmp(&other.x).then_with(|| self.axis.cmp(&other.axis))
            .then_with(|| self.side.cmp(&other.side))
            .then_with(|| if self.side < 0 { other.depth.cmp(&self.depth) } else { self.depth.cmp(&other.depth) })
    }
}

impl PartialOrd for Vertex {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> { Some(self.cmp(other)) }
}

/// 有向候选保持左侧材料。外部右号为 0，孔右号及左材料号在各自域内从 1 起。
#[derive(Clone, Copy)]
pub struct BoundaryEdge {
    pub vertices: [Vertex; 2],
    /// 同轴投影保存源载体引用。由冻结成品独立复证的正交矩形无需来源槽。
    pub source: Option<[usize; 2]>,
    pub curve: Curve,
    pub clockwise: bool,
    pub left: usize,
    pub right: usize,
}

impl BoundaryEdge {
    pub fn continues(self, next: Self) -> bool {
        self.curve == next.curve && self.clockwise == next.clockwise && self.left == next.left
            && self.right == next.right
    }

    pub fn key(self) -> (Curve, [Vertex; 2], bool) {
        (self.curve, self.vertices, !self.clockwise)
    }
}

/// @brief 将每个正材料投影段映成最多四条解析边，直接标记材料和孔的连通分量。
/// @pre bands 完整覆盖材料的开投影，按横坐标有序且不重叠。
/// @post 几何退化或幅值超出定宽返回 None；调用方随后检查每个点的单一入/出边。
/// @note 在一个连续投影段内，正、负半轴两支分别连通。出现无孔开区间时两支合并。
/// 内孔的正高度投影由无孔材料切断两端时才为有界补分量，其余连接外部。
/// @complexity B 为实际正材料切分区间数，时间 O(B)，回调至多 4B 次，固定控制空间。
pub fn build_boundary(
    bands: &[Band], cancel: CancellationToken<'_>, mut emit: impl FnMut(BoundaryEdge) -> Result<()>,
) -> Result<Option<[usize; 2]>> {
    let (mut left_id, mut right_id) = (0usize, 0usize);
    let mut start = 0;
    while start < bands.len() {
        let end = contiguous_end(bands, start, cancel)?;
        let run = &bands[start..end];
        let joined = next_open(run, 0, cancel)? != run.len();
        let bottom = left_id.checked_add(1).ok_or_else(capacity_error)?;
        let top = if joined { bottom } else { bottom.checked_add(1).ok_or_else(capacity_error)? };
        left_id = top;
        let mut i = 0;
        while let Some(band) = run.get(i) {
            observe(cancel)?;
            if band.inner.is_none() {
                if !emit_pair(*band, band.outer, [bottom, top], 0, false, &mut emit)? { return Ok(None); }
                i += 1;
                continue;
            }
            let hole_end = next_open(run, i, cancel)?;
            let right = if i != 0 && hole_end != run.len() {
                right_id = right_id.checked_add(1).ok_or_else(capacity_error)?;
                right_id
            } else { 0 };
            for band in &run[i..hole_end] {
                observe(cancel)?;
                let inner = band.inner.expect("孔包络开区间");
                if !(emit_pair(*band, band.outer, [bottom, top], 0, false, &mut emit)?
                    && emit_pair(*band, inner, [bottom, top], right, true, &mut emit)?) { return Ok(None); }
            }
            i = hole_end;
        }
        start = end;
    }
    Ok(Some([left_id, right_id]))
}

/// 连续有孔区间可跨越任意数量的投影片。查到无孔开区间或本次投影段的末尾即停。
fn next_open(bands: &[Band], mut index: usize, cancel: CancellationToken<'_>) -> Result<usize> {
    while let Some(band) = bands.get(index) {
        observe(cancel)?;
        if band.inner.is_none() { break; }
        index += 1;
    }
    Ok(index)
}

fn contiguous_end(bands: &[Band], start: usize, cancel: CancellationToken<'_>) -> Result<usize> {
    let mut end = start + 1;
    while end < bands.len() && bands[end - 1].range[1] == bands[end].range[0] {
        observe(cancel)?;
        end += 1;
    }
    Ok(end)
}

fn emit_pair(
    band: Band, sides: ProfileSide, left: [usize; 2], right: usize, hole: bool,
    emit: &mut impl FnMut(BoundaryEdge) -> Result<()>,
) -> Result<bool> {
    for (i, (curve, source)) in [(sides.bottom, sides.bottom_source), (sides.top, sides.top_source)].into_iter().enumerate() {
        let forward = (i == 0) != hole;
        let [a, b] = if forward { band.range } else { [band.range[1], band.range[0]] };
        let point = |x| {
            let depth = curve.height(band.axis, x)?;
            (depth >= Q::ZERO).then_some(Vertex {
                x, axis: band.axis, depth, side: if depth == Q::ZERO { 0 } else if i == 0 { -1 } else { 1 },
            })
        };
        let (Some(a), Some(b)) = (point(a), point(b)) else { return Ok(false); };
        emit(BoundaryEdge { vertices: [a, b], source: Some(source), curve, clockwise: hole, left: left[i], right })?;
    }
    Ok(true)
}
