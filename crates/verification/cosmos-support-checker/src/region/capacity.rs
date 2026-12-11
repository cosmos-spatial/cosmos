use super::projection;
use crate::error::{observe, overflow, rejected};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{
    ArrangementMaterial, FragmentIntersectionPoint, PrimitiveFragment, SupportPredicates,
    axis_probe_pair_layouts,
};
use cosmos_memory::BufferLayout;
use cosmos_numeric::{QuadraticComparisonCapacity, RationalRef, quadratic_comparison_capacity};

/// 二维独立检查所需的受控暂存布局。两组缓冲在同一检查期间活跃。
pub struct RegionCheckCapacity {
    indices: BufferLayout<u64>,
    workspace: BufferLayout<u32>,
    pub(super) tree: usize,
    pub(super) heights: usize,
    pub(super) compare: QuadraticComparisonCapacity,
    pub(super) germ: QuadraticComparisonCapacity,
    pub(super) affine: usize,
    pub(super) pair_work: usize,
    pub(super) pair_output: usize,
    pub(super) carrier_bits: u64,
    pub(super) endpoint_bits: u64,
}

impl RegionCheckCapacity {
    pub fn indices_layout(&self) -> BufferLayout<u64> {
        self.indices
    }
    pub fn workspace_layout(&self) -> BufferLayout<u32> {
        self.workspace
    }
}

/// @brief 按同批细分点、原子边载体和已存探针见证的各自实际位长规划独占暂存。
/// @complexity O(V+A+C) 次描述读取，无分配和写入，V 为细分点、A 为原子边、C 为分量。
/// @note 环序许可为 8L+7，L 取实际点及载体的有理分量上界。
/// 轴查询独立使用载体和端点许可。已记录命中只影响外层比较区，候选新根按配对保证准备。
/// 见证读器仍用原槽步长和原 GCD 许可。取消及错误原传。
pub fn region_check_capacity(
    candidate: &ArrangementMaterial<'_, '_, '_, '_, '_, '_>,
    cancel: CancellationToken<'_>,
) -> Result<RegionCheckCapacity> {
    observe(cancel)?;
    let faces = candidate.faces();
    let s = faces.components();
    let events = s.rotation().events();
    let v = s.vertex_count();
    let h = s.half_edge_count();
    let a = events.edge_count();
    let c = s.components().len();
    let r = s.cycle_count();
    let f = faces.face_count();
    let tree = projection::tree_words(h / 2)?;
    let heights = sum([v, scale(a, 2)?])?;
    let group = sum([scale(sum([r, 1])?, 3)?, f, r])?;
    let indices = sum([scale(v, 4)?, h, h / 2, scale(c, 2)?, tree, heights, group])?;
    let mut point_bits = 1;
    for i in 0..v {
        observe(cancel)?;
        let point = s.point(i).ok_or_else(rejected)?;
        match point {
            FragmentIntersectionPoint::Input(point) => {
                for value in [point.x, point.y] {
                    point_bits = point_bits.max(coordinate_bits(value.center(), value.radicand()));
                }
            }
            FragmentIntersectionPoint::Constructed(point) => {
                for value in [point.x(), point.y()] {
                    let (center, root) = value.components();
                    point_bits = point_bits.max(coordinate_bits(center, root.map(|(_, b)| b)));
                }
            }
        }
    }
    let mut primitive_bits = 1;
    let mut has_arc = false;
    for atom in 0..a {
        observe(cancel)?;
        let row = events.edge(atom).ok_or_else(rejected)?;
        let terms = match events
            .source_fragment(row.carrier_source())
            .ok_or_else(rejected)?
        {
            PrimitiveFragment::Segment { line, .. } => [line.a, line.b, line.c],
            PrimitiveFragment::Arc { circle, .. } => {
                has_arc = true;
                [circle.h, circle.k, circle.radius_squared]
            }
        };
        for term in terms {
            primitive_bits = primitive_bits.max(rational_bits(term));
        }
    }
    let mut carrier_bits = primitive_bits;
    let mut endpoint_bits = point_bits;
    let mut hit_bits = 1;
    for component in 0..c {
        let [axis, endpoint, recorded_hit] = faces
            .probe_component_widths(component, cancel)?
            .ok_or_else(rejected)?;
        carrier_bits = carrier_bits.max(axis);
        endpoint_bits = endpoint_bits.max(endpoint);
        hit_bits = hit_bits.max(recorded_hit);
    }
    let (pair_work, pair_output, pair_bits) = axis_probe_pair_layouts(carrier_bits, endpoint_bits, has_arc)?;
    let germ_bits = point_bits.max(primitive_bits).checked_mul(8)
        .and_then(|b| b.checked_add(7))
        .ok_or_else(overflow)?;
    let comparison_bits = pair_bits.max(germ_bits).max(hit_bits);
    let compare = quadratic_comparison_capacity(comparison_bits)?;
    let germ = quadratic_comparison_capacity(germ_bits)?;
    let affine = SupportPredicates::germ_workspace_words(germ_bits)?;
    let workspace = sum([
        compare.amplitude_layout().capacity(),
        affine,
        pair_work,
        pair_output,
        faces.probe_workspace_layout().capacity(),
    ])?;
    Ok(RegionCheckCapacity {
        indices: BufferLayout::for_capacity(u64::try_from(indices).map_err(|_| overflow())?)?,
        workspace: BufferLayout::for_capacity(u64::try_from(workspace).map_err(|_| overflow())?)?,
        tree,
        heights,
        compare,
        germ,
        affine,
        pair_work,
        pair_output,
        carrier_bits,
        endpoint_bits,
    })
}

fn sum(values: impl IntoIterator<Item = usize>) -> Result<usize> {
    values
        .into_iter()
        .try_fold(0usize, |acc, n| acc.checked_add(n).ok_or_else(overflow))
}

fn scale(value: usize, by: usize) -> Result<usize> {
    value.checked_mul(by).ok_or_else(overflow)
}

fn rational_bits(value: &RationalRef<'_, '_>) -> u64 {
    value.numerator().magnitude().bit_len().max(value.denominator().bit_len())
}

fn coordinate_bits(center: &RationalRef<'_, '_>, radicand: Option<&RationalRef<'_, '_>>) -> u64 {
    rational_bits(center).max(radicand.map_or(1, rational_bits))
}
