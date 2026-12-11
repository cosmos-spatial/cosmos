use crate::{
    SupportPoint,
    error::{observe, overflow, rejected},
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{CircleAxisWidths, EventMerge, FragmentPairWidths, PrimitiveFragment};
use cosmos_memory::BufferLayout;
use cosmos_numeric::{
    QuadraticComparisonCapacity, RationalRef, quadratic_comparison_capacity,
};
use core::mem::size_of;

/// 事件几何核验的独占控制与幅值布局，不含已活的候选、原始输入和外层控制成本。
pub struct EventEmbeddingCapacity {
    indices: BufferLayout<u64>,
    workspace: BufferLayout<u32>,
    pub(super) pair_widths: FragmentPairWidths,
    pub(super) pair_work: usize,
    pub(super) pair_output: usize,
    pub(super) compare: QuadraticComparisonCapacity,
}

impl EventEmbeddingCapacity {
    pub fn indices_layout(&self) -> BufferLayout<u64> {
        self.indices
    }
    pub fn workspace_layout(&self) -> BufferLayout<u32> {
        self.workspace
    }

    /// 扫描、上界计算和规划转交的新增固定控制。调用方另计本布局及其结果槽。
    pub fn width_control_bytes() -> usize {
        size_of::<(CircleAxisWidths, [u64; 6], [Option<u64>; 2], [FragmentPairWidths; 2])>()
    }

    /// 外层在共用几何控制之外计入的固定费用。定容返回后才开始核验，两段临时控制
    /// 复用同一额度；跨阶段持有的布局、结果和独占槽由调用方另计。
    pub fn fixed_control_bytes() -> usize {
        Self::width_control_bytes().max(super::incidence::additional_control_bytes())
    }
}

/// @brief 从原始片段和实际候选顶点定容。预检索引位宽，用同一片对许可规划和执行。
/// @post 载体与端点资格保留原 H/E。外层比较许可覆盖全部实际顶点及可构造候选。
/// @complexity N 为原始出现数，V 为顶点数。O(N+V) 次描述读取，无动态分配。
/// @note 权威原片没有弧时只规划线线。有弧时圆圆下游可使用约分根轴界，根轴临时构造
/// 保持原许可。取消和容量错误原传。
pub fn event_embedding_capacity(
    events: &EventMerge<'_, '_, '_, '_, '_>,
    cancel: CancellationToken<'_>,
) -> Result<EventEmbeddingCapacity> {
    observe(cancel)?;
    let n = events.source_count();
    let edges = events.edge_count();
    for count in [
        n,
        edges,
        events.point_count(),
        events.original_contours().len(),
    ] {
        u32::try_from(count).map_err(|_| overflow())?;
    }
    let broad = crate::pair_scan::index_count(n)?;
    let indices = edges
        .checked_mul(3)
        .and_then(|count| count.checked_add(n))
        .and_then(|count| count.checked_add(events.edge_source_count()))
        .and_then(|count| count.checked_add(broad))
        .ok_or_else(overflow)?;
    let (mut h, mut e) = (1, 1);
    let mut circles = CircleAxisWidths::default();
    for contour in events.original_contours() {
        observe(cancel)?;
        for &fragment in contour.fragments {
            observe(cancel)?;
            let (carrier, endpoints) = match fragment {
                PrimitiveFragment::Segment { line, endpoints } => {
                    (rational_bits(line.a).max(rational_bits(line.b)).max(rational_bits(line.c)), endpoints)
                }
                PrimitiveFragment::Arc {
                    circle, endpoints, ..
                } => (circles.include(circle), endpoints),
            };
            h = h.max(carrier);
            for p in endpoints {
                for q in [p.x, p.y] {
                    e = e.max(rational_bits(q.center()));
                    if let Some(radical) = q.radicand() {
                        e = e.max(rational_bits(radical));
                    }
                }
            }
        }
    }
    let pair_widths = FragmentPairWidths::new(h, e).with_reduced_circle_axis(circles.bound());
    let (pair_work, pair_output, pair_bits) = if circles.has_circle() {
        pair_widths.recheck_layouts()?
    } else {
        pair_widths.line_pair_layouts()?
    };
    let mut bits = pair_bits.max(h).max(e);
    for vertex in 0..events.point_count() {
        observe(cancel)?;
        let p = events.point(vertex).ok_or_else(rejected)?;
        for value in SupportPoint::from_intersection(&p).0 {
            bits = bits.max(limb_bits(value.center)?);
            if let Some((_, b)) = value.radical {
                bits = bits.max(limb_bits(b)?);
            }
        }
    }
    let compare = quadratic_comparison_capacity(bits)?;
    let words = compare.amplitude_layout().capacity().checked_add(pair_work)
        .and_then(|count| count.checked_add(pair_output))
        .ok_or_else(overflow)?;
    Ok(EventEmbeddingCapacity {
        indices: BufferLayout::for_capacity(u64::try_from(indices).map_err(|_| overflow())?)?,
        workspace: BufferLayout::for_capacity(u64::try_from(words).map_err(|_| overflow())?)?,
        pair_widths,
        pair_work,
        pair_output,
        compare,
    })
}

fn rational_bits(value: &RationalRef<'_, '_>) -> u64 {
    value
        .numerator()
        .magnitude()
        .bit_len()
        .max(value.denominator().bit_len())
}

fn limb_bits(value: crate::SupportRational<'_>) -> Result<u64> {
    let limbs = value.numerator.len().max(value.denominator.len());
    u64::try_from(limbs)
        .ok()
        .and_then(|count| count.checked_mul(32))
        .ok_or_else(overflow)
}
