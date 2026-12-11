use crate::{PublishedRegionEdge, RegionPoint, RegionRational};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{
    CanonicalCarrier, FaceProbeEvidence, PointInput, RationalLineInput, RefinedHalfEdgeView,
};
use cosmos_memory::BufferLayout;
use cosmos_numeric::{
    IntegerRef, NaturalCapacity, NaturalRef, QuadraticComparisonCapacity, QuadraticWorkspace,
    RadicalRef, RationalRef, RationalSlot, RationalWorkspace,
};
use cosmos_region_boundary::{
    CanonicalRegionBoundaryEdge, CanonicalRegionBoundaryEdgeKey, RegionBoundaryEdge, StableRegionBoundaryEdge,
};
use core::{cmp::Ordering, mem::size_of};

/// 当前有理直线段调用图的显式控制对象，逐阶段相加保守覆盖。
/// 组内类型数对应 crate README 的固定控制表，所有幅值和批量索引另外计费。
pub(super) fn local_bytes() -> usize {
    let reborrow = size_of::<(
        [Result<NaturalCapacity>; 4], [BufferLayout<u32>; 2], [RegionRational<'_>; 3], Result<Rational<'_>>,
        Option<RegionPoint<'_>>, Option<PublishedRegionEdge<'_>>,
    )>() + traversal(6, 12);

    let rotation = size_of::<(
        [CanonicalCarrier<'_, '_, '_>; 4], [RefinedHalfEdgeView; 2],
        [PointInput<'_, '_, '_>; 2], [RationalSlot<'_>; 3], [Rational<'_>; 3],
        QuadraticWorkspace<'_>, [RationalWorkspace<'_>; 2], Result<Ordering>,
    )>() + traversal(8, 16);

    let face = size_of::<(
        FaceProbeEvidence<'_>, [Rational<'_>; 5], [RationalSlot<'_>; 8],
        [Rational<'_>; 4], [&mut [u32]; 8], [RationalWorkspace<'_>; 3],
        [NaturalRef<'_>; 3], [Result<NaturalCapacity>; 6], [Radical<'_>; 4],
        [&mut [u32]; 6],
    )>() + traversal(10, 24);

    let boundary = size_of::<(
        [Option<CanonicalRegionBoundaryEdgeKey<'_, '_, '_, '_, '_>>; 3],
        CanonicalRegionBoundaryEdge<'_, '_, '_>, StableRegionBoundaryEdge<'_>,
        [RegionBoundaryEdge; 2], [RefinedHalfEdgeView; 2],
        [RationalLineInput<'_, '_, '_>; 3], [IntegerRef<'_>; 6], [NaturalRef<'_>; 7],
        [Result<NaturalCapacity>; 2], Result<QuadraticComparisonCapacity>, [&mut [u32]; 14],
    )>() + traversal(10, 24);

    let publication = size_of::<(
        StableRegionBoundaryEdge<'_>, PublishedRegionEdge<'_>, RegionPoint<'_>, Point<'_>,
        [RegionRational<'_>; 3], [&Rational<'_>; 3], [usize; 6],
        [Option<&mut [u32]>; 2], [&[u32]; 4],
    )>() + traversal(7, 16);

    reborrow + rotation + face + boundary + publication
}

type Rational<'a> = RationalRef<'a, 'a>;
type Radical<'a> = RadicalRef<'a, 'a, 'a>;
type Point<'a> = cosmos_intersection::FragmentIntersectionPoint<'a, 'a, 'a, 'a, 'a>;

/// 逐路径的薄控制槽。切片按窗口、输入输出列、树和迭代借用计数。
/// 传入游标数涵盖目录索引、轴、方向、端点和比较状态，不乘输入规模。
fn traversal(slice_count: usize, cursor_count: usize) -> usize {
    slice_count * size_of::<&[u64]>() + cursor_count * size_of::<usize>()
        + size_of::<(
            [Result<usize>; 2], Result<Ordering>, Result<()>, [CancellationToken<'_>; 3],
        )>()
}
