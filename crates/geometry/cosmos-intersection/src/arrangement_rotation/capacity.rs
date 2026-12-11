use super::{affine::AFFINE_SLOTS, result::ArrangementRotation};
use crate::{
    CompleteEventMerge, EventMerge, FragmentIntersectionPoint, PrimitiveFragment,
    overlap_preflight::{bits, invalid, observe},
};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_memory::BufferLayout;
use cosmos_numeric::{
    NaturalCapacity, QuadraticBranch, QuadraticComparisonCapacity, QuadraticRef, RationalRef,
    quadratic_comparison_capacity,
};
use core::{alloc::Layout, mem::size_of};

/// 局部半边环序的受检存储尺寸，所有槽由调用方预备和计量。
pub struct ArrangementRotationCapacity {
    vertex_offsets: usize,
    half_edges: usize,
    pub(super) geometry_bits: u64,
    pub(super) comparison: QuadraticComparisonCapacity,
    pub(super) affine_limb_capacity: usize,
    workspace: BufferLayout<u32>,
}

impl ArrangementRotationCapacity {
    pub fn vertex_offset_slots(&self) -> usize {
        self.vertex_offsets
    }

    /// 出边顺序与左侧后继各需要这么多索引槽。
    pub fn half_edge_slots(&self) -> usize {
        self.half_edges
    }

    pub fn workspace_layout(&self) -> BufferLayout<u32> {
        self.workspace
    }
}

/// 单次环序的批次借用及受检存储尺寸。创建后由调用方按尺寸准备槽，再消费计划。
pub struct ArrangementRotationPlan<'s, 'a, 'n, 'd> {
    pub(super) complete: &'s CompleteEventMerge<'s, 's, 'a, 'n, 'd>,
    pub(super) capacity: ArrangementRotationCapacity,
}

impl ArrangementRotationPlan<'_, '_, '_, '_> {
    pub fn capacity(&self) -> &ArrangementRotationCapacity {
        &self.capacity
    }
}

impl<'b, 'o, 'a, 'n, 'd> CompleteEventMerge<'b, 'o, 'a, 'n, 'd> {
    /// @brief 为 `arrangement_rotation` 预检索引和保守幅值布局，沿用归并位数许可。
    /// @complexity O(1) 时间和附加空间。尺寸、位数或布局溢出返回容量错误。
    pub fn arrangement_rotation_capacity(&self) -> Result<ArrangementRotationCapacity> {
        self.rotation_capacity(self.rotation_bit_limit())
    }

    /// @brief 规划本批的 V+1 个行边界、两组各 2E 个半边索引和精确数值暂存。
    /// 纯线和含圆均读取同批载体与顶点的实际有理分量位长。所有布局均受检，无分配。
    /// @post 计划绑定本批不可变归并结果，环序成功结果保留构造仿射量前的位宽，供骨架复用。
    /// 调用方计量全部同时存活的槽及控制。
    /// @complexity O(N+V) 时间，N 为来源数，V 为精确顶点数，E 为原子开边数。
    /// 附加控制为 O(1)。取消或容量错误时不交付计划。
    pub fn plan_arrangement_rotation<'s>(
        &'s self,
        cancel: CancellationToken<'_>,
    ) -> Result<ArrangementRotationPlan<'s, 'a, 'n, 'd>>
    where
        'b: 's,
        'o: 's,
    {
        observe(cancel)?;
        let width = self.rotation_bits(cancel)?;
        if width > self.rotation_bit_limit() {
            return Err(overflow());
        }
        let capacity = self.rotation_capacity(width)?;
        observe(cancel)?;
        Ok(ArrangementRotationPlan { complete: self, capacity })
    }

    fn rotation_bit_limit(&self) -> u64 {
        self.carrier_bits.max(self.point_bits).max(1)
    }

    /// 读取本批来源载体和权威点的实值位宽，坐标中心和根内数均按分子绝对值与分母计。
    /// 槽中构造点已有精确表示，此处只借分量并取位长，无需再次构造或判定根式资格。
    fn rotation_bits(&self, cancel: CancellationToken<'_>) -> Result<u64> {
        let events = self.events();
        let mut width = 1;
        for source in 0..events.source_count() {
            observe(cancel)?;
            let coefficients = match events.source_fragment(source).ok_or_else(invalid)? {
                PrimitiveFragment::Segment { line, .. } => [line.a, line.b, line.c],
                PrimitiveFragment::Arc { circle, .. } => [circle.h, circle.k, circle.radius_squared],
            };
            for coefficient in coefficients {
                width = width.max(bits(coefficient));
            }
        }
        for vertex in 0..events.point_count() {
            observe(cancel)?;
            match events.point(vertex).ok_or_else(invalid)? {
                FragmentIntersectionPoint::Input(point) => {
                    for coordinate in [point.x, point.y] {
                        width = width.max(coordinate_bits(coordinate.center(), coordinate.radicand()));
                    }
                }
                FragmentIntersectionPoint::Constructed(point) => {
                    for coordinate in [point.x(), point.y()] {
                        let (center, radical) = coordinate.components();
                        width = width.max(coordinate_bits(center, radical.map(|(_, radicand)| radicand)));
                    }
                }
            }
        }
        Ok(width)
    }

    fn rotation_capacity(&self, bits: u64) -> Result<ArrangementRotationCapacity> {
        let vertex_offsets = self.events().point_count().checked_add(1).ok_or_else(overflow)?;
        let half_edges = self.events().edge_count().checked_mul(2).ok_or_else(overflow)?;
        Layout::array::<usize>(vertex_offsets).map_err(|_| overflow())?;
        Layout::array::<usize>(half_edges).map_err(|_| overflow())?;
        // 圆相关比较保留两坐标差的仿射形式，比较分量上界见 affine.rs。
        let (comparison_bits, affine_limb_capacity) = if self.circles == 0 {
            (bits, 0)
        } else {
            let affine_bits = bits.checked_mul(8).and_then(|n| n.checked_add(7)).ok_or_else(overflow)?;
            (affine_bits, NaturalCapacity::for_max_bits(affine_bits)?.limb_capacity())
        };
        let comparison = quadratic_comparison_capacity(comparison_bits)?;
        let words = affine_limb_capacity.checked_mul(AFFINE_SLOTS * 2)
            .and_then(|n| n.checked_add(comparison.amplitude_layout().capacity()))
            .ok_or_else(overflow)?;
        let workspace = BufferLayout::for_capacity(u64::try_from(words).map_err(|_| overflow())?)?;
        Ok(ArrangementRotationCapacity {
            vertex_offsets,
            half_edges,
            geometry_bits: bits,
            comparison,
            affine_limb_capacity,
            workspace,
        })
    }
}

impl ArrangementRotation<'_, '_, '_, '_> {
    /// 环序定容借用不可变几何的定长控制。来源和顶点依次扫描，取两段所需空间的较大值。
    /// 计量方另计计划、成功结果及各自的返回槽。本阶段无独占幅值槽。
    pub fn input_bits_control_bytes() -> usize {
        type Rational<'a> = RationalRef<'a, 'a>;
        type Fragment<'a> = PrimitiveFragment<'a, 'a, 'a>;
        type Point<'a> = FragmentIntersectionPoint<'a, 'a, 'a, 'a, 'a>;
        let scan = size_of::<(
            &CompleteEventMerge<'_, '_, '_, '_, '_>, &EventMerge<'_, '_, '_, '_, '_>,
            [u64; 4], [usize; 4], [CancellationToken<'_>; 2], Result<u64>, Result<()>,
        )>();
        let source = size_of::<(Option<Fragment<'_>>, Result<Fragment<'_>>, Fragment<'_>, [&Rational<'_>; 3])>();
        let vertex = size_of::<(
            Option<Point<'_>>, Result<Point<'_>>, Point<'_>, [&QuadraticRef<'_, '_, '_>; 2],
            [Option<&Rational<'_>>; 2], [&Rational<'_>; 2], Option<(QuadraticBranch, &Rational<'_>)>,
        )>();
        scan + source.max(vertex)
    }
}

fn coordinate_bits(center: &RationalRef<'_, '_>, radicand: Option<&RationalRef<'_, '_>>) -> u64 {
    bits(center).max(radicand.map_or(0, bits))
}

fn overflow() -> Error {
    Error::new(ErrorCode::RepresentationCapacityExceeded)
}
