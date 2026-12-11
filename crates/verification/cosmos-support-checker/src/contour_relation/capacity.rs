use crate::{
    CheckedEventEmbedding, SupportPoint, SupportRational,
    error::{observe, overflow, rejected},
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{PrimitiveFragment, SupportPredicates};
use cosmos_memory::BufferLayout;
use cosmos_numeric::{QuadraticComparisonCapacity, quadratic_comparison_capacity};

/// 本批识别所需的独占暂存布局。已有的输入、事件和执行控制由调用方另行计量。
pub struct ContourRelationCapacity {
    indices: BufferLayout<u64>,
    workspace: BufferLayout<u32>,
    pub(super) compare: QuadraticComparisonCapacity,
    pub(super) affine: usize,
}

impl ContourRelationCapacity {
    pub fn indices_layout(&self) -> BufferLayout<u64> {
        self.indices
    }

    pub fn workspace_layout(&self) -> BufferLayout<u32> {
        self.workspace
    }
}

/// @brief 核算全部原子边端关联和共点精确分支比较的布局。
/// @pre 输入为同批已检事件。所有索引换算、字数和对齐尺寸在分配或写入前检查。
/// @complexity V 个顶点、E 条原子边，时间 O(V+E) 次描述读取，常数个控制值。
/// @note 分支比较采用仿射有理分量界 8L+7，L 覆盖实际事件坐标和载体分量。
pub fn contour_relation_capacity(
    embedding: &CheckedEventEmbedding<'_, '_, '_, '_, '_, '_>,
    cancel: CancellationToken<'_>,
) -> Result<ContourRelationCapacity> {
    observe(cancel)?;
    let events = embedding.events();
    let count = events.edge_count().checked_mul(2)
        .and_then(|halves| halves.checked_add(events.point_count()))
        .ok_or_else(overflow)?;
    let indices = BufferLayout::for_capacity(u64::try_from(count).map_err(|_| overflow())?)?;
    let mut bits = 1;
    for vertex in 0..events.point_count() {
        observe(cancel)?;
        let point = events.point(vertex).ok_or_else(rejected)?;
        for value in SupportPoint::from_intersection(&point).0 {
            bits = bits.max(width(value.center)?);
            if let Some((_, root)) = value.radical {
                bits = bits.max(width(root)?);
            }
        }
    }
    for atom in 0..events.edge_count() {
        observe(cancel)?;
        let edge = events.edge(atom).ok_or_else(rejected)?;
        let terms = match events.source_fragment(edge.carrier_source()).ok_or_else(rejected)? {
            PrimitiveFragment::Segment { line, .. } => [line.a, line.b, line.c],
            PrimitiveFragment::Arc { circle, .. } => [circle.h, circle.k, circle.radius_squared],
        };
        for term in terms {
            bits = bits.max(width(SupportRational::from_ref(term))?);
        }
    }
    let affine_bits = bits.checked_mul(8)
        .and_then(|n| n.checked_add(7))
        .ok_or_else(overflow)?;
    let compare = quadratic_comparison_capacity(affine_bits)?;
    let affine = SupportPredicates::germ_workspace_words(affine_bits)?;
    let words = compare.amplitude_layout().capacity().checked_add(affine)
        .ok_or_else(overflow)?;
    let workspace = BufferLayout::for_capacity(u64::try_from(words).map_err(|_| overflow())?)?;
    observe(cancel)?;
    Ok(ContourRelationCapacity { indices, workspace, compare, affine })
}

fn width(value: SupportRational<'_>) -> Result<u64> {
    let limbs = value.numerator.len().max(value.denominator.len());
    u64::try_from(limbs).ok()
        .and_then(|n| n.checked_mul(32))
        .ok_or_else(overflow)
}
