use crate::{AlgebraicInset, AlgebraicRegion, ContactCurves, ConvexInset, ErosionCurves,
    ErosionPoints, IsolatedPoints, OrdinaryIntersection, PointSet, Region, Result, WireIntersection,
    WireIsolatedPoints, WireSet, Point, NearestPoints, AlgebraicNearestPoints, OffsetNearestPoints};

mod private {
    pub trait Sealed {}
}

/// 可交给 [`with_exact_export`] 管理的 SDK 精确几何所有者。
/// 实现由库封闭，借用、平台网格记录和调用方自定义容器没有该资格。
pub trait ExactExportGeometry: private::Sealed {}

macro_rules! owners {
    ($($owner:ty),* $(,)?) => {$(
        impl private::Sealed for $owner {}
        impl ExactExportGeometry for $owner {}
    )*};
}

owners!(PointSet, WireSet, Region, AlgebraicRegion, crate::RoundUnionTrace, crate::RoundIntersectionTrace,
    crate::RoundBooleanTrace, crate::AlgebraicWireIntersection, OrdinaryIntersection, ConvexInset,
    AlgebraicInset, crate::AlgebraicOrdinaryIntersection, ContactCurves, IsolatedPoints, ErosionCurves, ErosionPoints,
    WireIntersection, WireIsolatedPoints, Point, NearestPoints, AlgebraicNearestPoints, OffsetNearestPoints);

owners!(Option<NearestPoints>, Option<AlgebraicNearestPoints>, Option<OffsetNearestPoints>);

/// @brief 调用一次生产函数，以短作用域借出其成功交付的精确几何。
/// @post 生产失败时原样返回错误。消费结束时释放本次所有者，含消费失败或展开。
/// 共享页在最后合法所有者释放时归还。独立计算结果和显式共享遵循各自的所有权合同。
/// @complexity 包装层不申请或缓存几何，控制空间 O(1)。实际算子成本沿各自合同。
///
/// ```compile_fail
/// use cosmos_api::{Region, with_exact_export};
/// let escaped = with_exact_export(|| Region::rectangle([0,0],[4,4]), |exact| Ok(exact));
/// let _ = escaped.unwrap();
/// ```
///
/// ```compile_fail
/// use cosmos_api::{Region, with_exact_export};
/// let escaped = with_exact_export(|| Region::rectangle([0,0],[4,4]), |exact| Ok(exact.point(0)));
/// let _ = escaped.unwrap();
/// ```
///
/// ```compile_fail
/// use cosmos_api::{Region, with_exact_export};
/// let region = Region::rectangle([0,0],[4,4]).unwrap();
/// let _ = with_exact_export(|| Ok(&region), |_| Ok(()));
/// ```
pub fn with_exact_export<G: ExactExportGeometry, T>(
    produce: impl FnOnce() -> Result<G>,
    consume: impl for<'scope> FnOnce(&'scope G) -> Result<T>,
) -> Result<T> {
    let exact = produce()?;
    consume(&exact)
}
