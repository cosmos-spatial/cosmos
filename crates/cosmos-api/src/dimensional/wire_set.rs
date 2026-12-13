use crate::{CancellationToken, DirectedContour, Result, WireEdge, WirePoint, WireSource, WireSubinterval};
use cosmos_support_checker::{
    PublishedSupport,
    SupportBooleanOperation::{self, Difference, Intersection, SymmetricDifference, Union},
    boolean_published_supports_with_outer_control,
    publish_integer_support,
};
use core::mem::size_of;

/// 自持的精确一维支撑。几何由有限非零闭线段及解析闭圆弧的覆盖决定，允许空集。
/// 原始出现、方向和邻接作为来源记录保留。布尔运算返回新一轮的派生来源。
pub struct WireSet(pub(crate) PublishedSupport);

impl From<PublishedSupport> for WireSet {
    /// 接管库内 Checker 已发布的一维支撑及其来源记录。移动载荷，无分配或几何重检。
    fn from(published: PublishedSupport) -> Self {
        Self(published)
    }
}

impl WireSet {
    /// 从显式开闭的有序整纳米线弧轮廓构造精确支撑。
    ///
    /// 坐标及片段资格见 [`crate::DirectedFragment`]。每条轮廓必须非空且逐段端点相接。
    /// 声明闭合时首尾也须相接。开放轮廓首尾同坐标时仍保持独立的起、终经过。
    /// 接纳多分量、回走、交叉和相切。空批次得到空支撑。
    pub fn from_directed_contours(contours: &[DirectedContour<'_>]) -> Result<Self> {
        Self::from_directed_contours_with_cancel(contours, CancellationToken::empty())
    }

    /// 可取消的精确构造。所有暂存归还后，在移交前再次观察取消。
    pub fn from_directed_contours_with_cancel(
        contours: &[DirectedContour<'_>], cancel: CancellationToken<'_>,
    ) -> Result<Self> {
        let control = size_of::<([&[DirectedContour<'_>]; 2], [Result<Self>; 2], CancellationToken<'_>, u64)>() as u64;
        publish_integer_support(contours, cancel, control).map(Self)
    }

    pub fn is_empty(&self) -> bool { self.edge_count() == 0 }
    pub fn point_count(&self) -> usize { self.0.point_count() }
    pub fn edge_count(&self) -> usize { self.0.edge_count() }
    pub fn source_count(&self) -> usize { self.0.source_count() }
    pub fn contour_count(&self) -> usize { self.0.contour_count() }

    /// 借出本结果中的必要点。点以精确 `(x,y)` 字典序编号。
    pub fn point(&self, index: usize) -> Option<WirePoint<'_>> { self.0.point(index) }
    /// 按当前支撑的边号读取端点和解析载体。直边端点按字典序，圆弧沿逆时针方向。
    pub fn edge(&self, index: usize) -> Option<WireEdge<'_>> { self.0.edge(index) }
    /// 读取当前边的有向来源子区间。任一索引越界返回 `None`。
    pub fn subinterval(&self, edge: usize, index: usize) -> Option<WireSubinterval<'_>> { self.0.subinterval(edge, index) }
    /// O(1) 读取一条轮廓对应的连续展平来源范围，越界返回 `None`。
    pub fn contour_source_range(&self, contour: usize) -> Option<core::ops::Range<usize>> {
        self.0.contour_source_range(contour)
    }
    /// 将当前结果的展平来源号定位到原轮廓、片段和显式邻接。
    pub fn source(&self, index: usize) -> Option<WireSource> { self.0.source(index) }

    /// 求同坐标合同下两份一维支撑的正则并集。
    pub fn unite(&self, other: &Self) -> Result<Self> {
        self.unite_with_cancel(other, CancellationToken::empty())
    }
    /// 可取消的正则并集。
    pub fn unite_with_cancel(&self, other: &Self, cancel: CancellationToken<'_>) -> Result<Self> {
        self.apply(other, Union, cancel)
    }

    /// 求一维正则交。共享非零曲段保留闭端点，纯点交返回空支撑。
    pub fn intersect(&self, other: &Self) -> Result<Self> {
        self.intersect_with_cancel(other, CancellationToken::empty())
    }
    /// 可取消的一维正则交。
    pub fn intersect_with_cancel(&self, other: &Self, cancel: CancellationToken<'_>) -> Result<Self> {
        self.apply(other, Intersection, cancel)
    }

    /// 求 `self` 减 `other` 的一维正则差。保留开曲段的闭包，切口端点随曲段保留。
    pub fn difference(&self, other: &Self) -> Result<Self> {
        self.difference_with_cancel(other, CancellationToken::empty())
    }
    /// 可取消的一维有序正则差。
    pub fn difference_with_cancel(&self, other: &Self, cancel: CancellationToken<'_>) -> Result<Self> {
        self.apply(other, Difference, cancel)
    }

    /// 求一维正则对称差，取仅由一侧覆盖的全部非零开曲段的闭包。
    pub fn symmetric_difference(&self, other: &Self) -> Result<Self> {
        self.symmetric_difference_with_cancel(other, CancellationToken::empty())
    }
    /// 可取消的一维正则对称差。
    pub fn symmetric_difference_with_cancel(&self, other: &Self, cancel: CancellationToken<'_>) -> Result<Self> {
        self.apply(other, SymmetricDifference, cancel)
    }

    fn apply(&self, other: &Self, op: SupportBooleanOperation, cancel: CancellationToken<'_>) -> Result<Self> {
        let control = size_of::<(
            [[&Self; 2]; 3], [SupportBooleanOperation; 2], [CancellationToken<'_>; 3], [Result<Self>; 2], u64,
        )>() as u64;
        boolean_published_supports_with_outer_control(&self.0, &other.0, op, cancel, control).map(Self)
    }
}
