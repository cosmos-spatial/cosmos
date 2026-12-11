use crate::{PublishedRegionGeometry, RegionCoordinate, RegionRational};
use cosmos_foundation::Result;
use cosmos_intersection::{
    ArcDirection, CanonicalCarrier, FaceProbeEvidence,
    FragmentIntersectionPoint, PointInput,
    RationalCircleInput, RefinedHalfEdgeView, SupportPredicates,
};
use cosmos_numeric::{
    NaturalCapacity, NaturalRef, QuadraticBranch, QuadraticRef, RadicalRef, RationalRef,
    RationalSlot, RationalWorkspace,
};
use cosmos_region_boundary::RegionBoundaryGeometry;
use core::{cmp::Ordering, mem::size_of};

type Rational<'a> = RationalRef<'a, 'a>;
type Radical<'a> = RadicalRef<'a, 'a, 'a>;

/// 线弧路径增加的具名固定控制。批量列、精确幅值和见证存储继续按槽计费。
pub(super) fn local_bytes() -> usize {
    let input_and_bounds = size_of::<(
        [Option<(QuadraticBranch, RegionRational<'_>)>; 2], [RegionCoordinate<'_>; 2],
        [Option<Rational<'_>>; 4], [Result<QuadraticRef<'_, '_, '_>>; 4],
        [PointInput<'_, '_, '_>; 4], [RationalCircleInput<'_, '_, '_>; 2],
        [ArcDirection; 2], [u8; 8], [Radical<'_>; 3], [usize; 8],
    )>();

    // 面窗口、圆的距离平方极值、水平射线双根、Checker 轴查询的分支补充。
    let faces_and_checker = size_of::<(
        [RationalCircleInput<'_, '_, '_>; 4], [RationalSlot<'_>; 12],
        [Rational<'_>; 14], [RationalWorkspace<'_>; 3], [NaturalRef<'_>; 8],
        [Result<NaturalCapacity>; 8], [&mut [u32]; 10],
        [Option<QuadraticBranch>; 4], [Radical<'_>; 6], FaceProbeEvidence<'_>,
        [Result<Ordering>; 4], [usize; 16],
    )>();

    // 规范全圆的极值、圆周连续性及发布二次分量逐项回读。
    let boundary_and_publication = size_of::<(
        [RefinedHalfEdgeView; 2], [CanonicalCarrier<'_, '_, '_>; 2],
        [FragmentIntersectionPoint<'_, '_, '_, '_, '_>; 2], SupportPredicates<'_, '_>,
        [Option<usize>; 2], Option<Ordering>, [usize; 8], [bool; 2],
        PublishedRegionGeometry<'_>, RegionBoundaryGeometry<'_, '_, '_>,
        [(RegionCoordinate<'_>, &QuadraticRef<'_, '_, '_>); 2],
        [Option<(QuadraticBranch, &Rational<'_>)>; 2], [ArcDirection; 2],
    )>();

    input_and_bounds + faces_and_checker + boundary_and_publication
}
