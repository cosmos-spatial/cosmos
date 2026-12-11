use super::point::EventPointSlot;
use super::storage::{EdgeCoverageSlot, EventCutSlot, EventEdge, EventSource, PointCoverageSlot};
use crate::{
    FragmentPairCapacity, FragmentPairWidths,
    capacity::line_circle_component_bits, overlap_preflight::invalid,
    pair_capacity::{capacity_for_types, capacity_for_widths, circle_axis_bits},
};
use cosmos_foundation::{Error, ErrorCode, Result};
use cosmos_memory::BufferLayout;
use cosmos_numeric::{QuadraticComparisonCapacity, quadratic_comparison_capacity};
use core::alloc::Layout;

/// 受检的幅值和定长描述容量。点/边来源槽数由调用者按实际预算另行指定。
pub struct EventMergeCapacity {
    pub(super) pairs: usize,
    pub(super) h: u64,
    pub(super) e: u64,
    segments: Option<FragmentPairCapacity>,
    arcs: Option<FragmentPairCapacity>,
    mixed: Option<FragmentPairCapacity>,
    unpaired: Option<QuadraticComparisonCapacity>,
    sources: usize,
    points: usize,
    cuts: usize,
    work: BufferLayout<u32>,
    pair_amplitudes: BufferLayout<u32>,
}

impl EventMergeCapacity {
    pub fn source_slots(&self) -> usize {
        self.sources
    }
    pub fn point_slots(&self) -> usize {
        self.points
    }
    pub fn cut_slots(&self) -> usize {
        self.cuts
    }
    /// 同时覆盖排序暂存索引和成功结果的顶点索引。
    pub fn order_slots(&self) -> usize {
        self.points
    }
    /// 足以容纳所有可能的原子开边；执行可按实际产出接收更短槽。
    pub fn edge_slots(&self) -> usize {
        self.cuts
    }
    pub fn workspace_layout(&self) -> BufferLayout<u32> {
        self.work
    }
    /// 按所有提交对均为幅值需求最大的类型给出的保守上界。
    /// 实际可以按各异载体对所需字数独立求和，执行按实际占用检查。
    pub fn pair_amplitudes_layout(&self) -> BufferLayout<u32> {
        self.pair_amplitudes
    }

    pub(super) fn pair(&self, first_arc: bool, second_arc: bool) -> Result<&FragmentPairCapacity> {
        match (first_arc, second_arc) {
            (false, false) => self.segments.as_ref(),
            (true, true) => self.arcs.as_ref(),
            _ => self.mixed.as_ref(),
        }
        .ok_or_else(invalid)
    }

    pub(super) fn qualification(&self) -> Result<&QuadraticComparisonCapacity> {
        self.segments.as_ref().map(|pair| &pair.qualification)
            .or(self.unpaired.as_ref()).ok_or_else(invalid)
    }

    pub(super) fn ranking(&self) -> Result<&QuadraticComparisonCapacity> {
        // 全局点序跨对比较，圆上切分还读原圆心。每个过滤许可已包含 H/E。
        // 收紧圆圆后，线圆过滤许可可能最大。
        self.pair_plans()
            .map(|pair| &pair.filtering)
            .max_by_key(|capacity| capacity.input_max_bits())
            .or(self.unpaired.as_ref()).ok_or_else(invalid)
    }

    fn pair_plans(&self) -> impl Iterator<Item = &FragmentPairCapacity> {
        [&self.segments, &self.arcs, &self.mixed].into_iter().filter_map(Option::as_ref)
    }
}

/// @brief 规划给定 N 个源出现、P 个提交对的批量归并。
/// H/E 分别覆盖规范有理载体与源端点分量位长，均须正。描述、对齐、
/// 输入和其它同时存活的控制对象仍由外层计量。
/// 点至多 2N+2P，载体切分观察至多 2N+4P。边槽至多后者，来源槽独立于此上界。
/// O(1)，尺寸或字节溢出返回 RepresentationCapacityExceeded，无申请。
pub fn event_merge_capacity(
    sources: usize,
    pairs: usize,
    carrier_max_bits: u64,
    endpoint_max_bits: u64,
) -> Result<EventMergeCapacity> {
    let h = carrier_max_bits;
    let e = endpoint_max_bits;
    if h == 0 || e == 0 {
        return Err(invalid());
    }
    let segments = capacity_for_types(false, false, h, e)?;
    let arcs = capacity_for_types(true, true, h, e)?;
    let mixed = capacity_for_types(false, true, h, e)?;
    EventMergeCapacity::assemble(sources, pairs, [h, e], Some(segments), Some(arcs), Some(mixed), None)
}

/// @brief 为绑定候选规划可复用工作区及跨对独占输出。
/// @pre H/E 覆盖原片。仅当同一批权威原片包含弧时，has_arc 才为真。
/// @post 空配对仍比较所有端点与圆参数。有候选时纯线只布局线线，含弧批保守覆盖三类。
/// @complexity O(1)，不读取候选对，不申请。跨对输出按对数乘最大单对输出，乘加受检。
pub(crate) fn bound_event_merge_capacity(
    sources: usize,
    pairs: usize,
    widths: &FragmentPairWidths,
    has_arc: bool,
) -> Result<EventMergeCapacity> {
    let [h, e] = widths.original_bits();
    if h == 0 || e == 0 {
        return Err(invalid());
    }
    if pairs == 0 {
        let compare = quadratic_comparison_capacity(h.max(e))?;
        return EventMergeCapacity::assemble(sources, pairs, [h, e], None, None, None, Some(compare));
    }
    let segments = capacity_for_widths(false, false, widths)?;
    let arcs = has_arc.then(|| capacity_for_widths(true, true, widths)).transpose()?;
    let mixed = has_arc.then(|| capacity_for_widths(false, true, widths)).transpose()?;
    EventMergeCapacity::assemble(sources, pairs, [h, e], Some(segments), arcs, mixed, None)
}

/// 保留规范支撑及直接兼容环序的原有宽许可，无需构造通用片对布局。
pub(crate) fn support_point_bits([h, e]: [u64; 2]) -> Result<u64> {
    Ok(h.max(e).max(line_circle_component_bits(circle_axis_bits(h)?)?))
}

impl EventMergeCapacity {
    fn assemble(
        sources: usize,
        pairs: usize,
        [h, e]: [u64; 2],
        segments: Option<FragmentPairCapacity>,
        arcs: Option<FragmentPairCapacity>,
        mixed: Option<FragmentPairCapacity>,
        unpaired: Option<QuadraticComparisonCapacity>,
    ) -> Result<Self> {
        let (points, cuts) = descriptor_slots(sources, pairs)?;
        let mut capacity = Self {
            pairs, h, e, segments, arcs, mixed, unpaired, sources, points, cuts,
            work: layout(0)?,
            pair_amplitudes: layout(0)?,
        };
        let mut work = capacity.unpaired.as_ref().map_or(0, |cmp| cmp.amplitude_layout().capacity());
        let mut pair_words = 0;
        for pair in capacity.pair_plans() {
            work = work.max(pair.workspace_layout().capacity());
            pair_words = pair_words.max(pair.output_layout().capacity());
        }
        capacity.work = layout(work)?;
        capacity.pair_amplitudes = layout(pairs.checked_mul(pair_words).ok_or_else(overflow)?)?;
        Ok(capacity)
    }
}

fn descriptor_slots(sources: usize, pairs: usize) -> Result<(usize, usize)> {
    let endpoints = sources.checked_mul(2).ok_or_else(overflow)?;
    let intersections = pairs.checked_mul(2).ok_or_else(overflow)?;
    let points = endpoints.checked_add(intersections).ok_or_else(overflow)?;
    let cuts = points.checked_add(intersections).ok_or_else(overflow)?;

    check_layout::<EventSource>(sources)?;
    check_layout::<EventPointSlot<'static, 'static, 'static, 'static>>(points)?;
    check_layout::<usize>(points)?;
    check_layout::<EventCutSlot>(cuts)?;
    check_layout::<EventEdge>(cuts)?;

    Ok((points, cuts))
}

/// 两类来源缓冲由调用者按期望可交付的记录数定容，不要求预备二次上界。
pub(super) fn check_coverage_layout(points: usize, edges: usize) -> Result<()> {
    check_layout::<PointCoverageSlot>(points)?;
    check_layout::<EdgeCoverageSlot>(edges)
}

fn check_layout<T>(count: usize) -> Result<()> {
    Layout::array::<T>(count).map_err(|_| overflow())?;
    Ok(())
}

fn layout(words: usize) -> Result<BufferLayout<u32>> {
    BufferLayout::for_capacity(u64::try_from(words).map_err(|_| overflow())?)
}

pub(super) fn overflow() -> Error {
    Error::new(ErrorCode::RepresentationCapacityExceeded)
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::num::NonZeroU64;

    #[test]
    fn bound_ranking_selects_widest_pair_filtering() {
        // 半径平方 4 的原点圆配 y=1/257；原始 H/E 为 9 位，约分根轴许可为 4 位。
        let widths = FragmentPairWidths::new(9, 9).with_reduced_circle_axis(NonZeroU64::new(4));
        let plan = bound_event_merge_capacity(2, 1, &widths, true).unwrap();
        let filtering = |left, right| plan.pair(left, right).unwrap().filtering.input_max_bits();
        let mixed = filtering(false, true);
        assert!(mixed > filtering(false, false));
        assert!(mixed > filtering(true, true));
        assert_eq!(plan.ranking().unwrap().input_max_bits(), mixed);
    }
}
