use crate::{DirectedFragment, FillRule, Point, RegionComponent, RegionEdge, RegionPoint, RegionPointLocation,
    RegionPointLocations, RegionWalk, Result};
use cosmos_foundation::CancellationToken;
use cosmos_region_boundary_checker::{PublishedRegion, locate_region, locate_region_batch, publish_integer_contours};

/// 已独立检查且自持的二维正则闭区域。编号只属于当前结果。
pub struct Region(pub(crate) PublishedRegion);

impl From<PublishedRegion> for Region {
    /// 接管同一工作区库内入口已发布的区域，包括线弧、孔、空集及精确根式端点。
    /// 移动原载荷，无分配、几何拷贝或再次核验。
    fn from(published: PublishedRegion) -> Self {
        Self(published)
    }
}

impl Region {
    /// 查询同一坐标系中的整纳米 P0 点，精确区分开内部、闭边界和外部。
    pub fn locate(&self, point: Point) -> Result<RegionPointLocation> {
        self.locate_with_cancel(point, CancellationToken::empty())
    }

    /// 可取消的单点定位。在冻结边界上做 O(E) 次定域几何操作，E 为边数。
    /// 孔、相切、圆极点和二次端点使用真实坐标；不重建排列。工作区由本次调用独占。
    pub fn locate_with_cancel(&self, point: Point, cancel: CancellationToken<'_>) -> Result<RegionPointLocation> {
        let outer = core::mem::size_of::<([&Self; 2], [Point; 2], [CancellationToken<'_>; 2], [Result<RegionPointLocation>; 2])>();
        locate_region(&self.0, point, cancel, outer as u64)
    }

    /// 批量精确定位，按原输入顺序交付完整自持结果。重复查询保留独立序号。
    pub fn locate_batch(&self, points: &[Point]) -> Result<RegionPointLocations> {
        self.locate_batch_with_cancel(points, CancellationToken::empty())
    }

    /// 可取消的批量定位。索引使用本调用的受控工作区，不缓存于区域。
    /// E 条边、M 个查询、U 个不同整纳米高度，最多做 O((E+M)(1+log(U+1))log(E+M+1)) 次定域几何操作，
    /// 占用 O(E+M) 个记录及独占精确幅值工作区。取消、预算或资源失败时不交付部分结果。
    pub fn locate_batch_with_cancel(&self, points: &[Point], cancel: CancellationToken<'_>) -> Result<RegionPointLocations> {
        let outer = core::mem::size_of::<([&Self; 2], [&[Point]; 2], [CancellationToken<'_>; 2], [Result<RegionPointLocations>; 2])>();
        locate_region_batch(&self.0, points, cancel, outer as u64)
    }

    /// 在按显式填充规则解释的原始闭直边轮廓上批量定位。
    ///
    /// 每条轮廓至少有两个整纳米 P0 顶点。从末顶点隐式连回首顶点；
    /// 相邻顶点（包括这对首尾）须不同，否则返回 `ContractMismatch`。
    /// 允许自交、相切、重绕、折返和不同轮廓共边。按规则选取绕数满足条件的开面，
    /// 再取闭包。空轮廓批得到空材料，往返边自身不会形成材料。
    /// 点位于源边时依据相邻开扇区的材料位裁决，可返回内部、边界或外部。
    /// 输出自持且按原序对应，包括重号。全程使用整数谓词，无量化或求交建面。
    /// 共享存储按实际借用区间的并集计费，每个源轮廓仍独立参与绕数。
    pub fn locate_filled_contours_batch(
        contours: &[&[Point]], rule: FillRule, points: &[Point],
    ) -> Result<RegionPointLocations> {
        Self::locate_filled_contours_batch_with_cancel(contours, rule, points, CancellationToken::empty())
    }

    /// 可取消的原始闭直边批量定位。
    ///
    /// 输入语义同 [`Self::locate_filled_contours_batch`]。空查询也检查输入。
    /// E 条边、Q 个查询、V 次实际盒树节点访问，F 为各不同查询的入射方向数之和，
    /// 时间为 O(E log(E+1) + Q log(Q+1) + V + F log(E+1))，空间为 O(E+Q)。
    /// 高度重合、盒重叠可增加 V。只在本调用内持有暂存，无共享可写状态。
    /// 乱序借用无法按保守上界准入地址表时，按每批八个不同起点复扫目录，精确计费。
    /// C 条轮廓、D 个不同起点，此预算后备增加 O(C(1+ceil(D/8))) 时间和常量存储。
    /// 取消或失败时清理暂存和未提交结果，返回原阶段的错误。
    pub fn locate_filled_contours_batch_with_cancel(
        contours: &[&[Point]], rule: FillRule, points: &[Point], cancel: CancellationToken<'_>,
    ) -> Result<RegionPointLocations> {
        let outer = core::mem::size_of::<([&[&[Point]]; 2], [&[Point]; 2], [FillRule; 2],
            [CancellationToken<'_>; 2], [Result<RegionPointLocations>; 2])>() as u64;
        cosmos_region_boundary_checker::locate_filled_contours_batch(contours, rule, points, cancel, outer)
    }

    /// 构造与坐标轴对齐的实心矩形。角点为 `[x, y]`，单位为整纳米。
    ///
    /// 每个坐标须在 `[-1_000_000_000, 1_000_000_000]` 内，两轴的上界均须严格
    /// 大于下界。超范围返回 `CoordinateOutOfRange`，零宽、零高或逆序
    /// 返回 `ContractMismatch`。构造以四条精确线段完成一次独立检查与发布。
    pub fn rectangle(lower: [i32; 2], upper: [i32; 2]) -> Result<Self> {
        crate::rectangle::publish(lower, upper)
    }

    /// 由按材料在左定向的完整边界构造区域。每条轮廓都须非空、精确连续且闭合。
    ///
    /// 各开边须恰好出现一次，且每个面的材料值须为 0 或 1，否则返回
    /// `CandidateRejected`。空批次得到空区域。片段单位、范围及原始输入错误见
    /// [`DirectedFragment`]。输出自持，保留解析圆弧和精确坐标。
    pub fn from_directed_boundaries(contours: &[&[DirectedFragment]]) -> Result<Self> {
        Self::from_directed_boundaries_with_cancel(contours, CancellationToken::empty())
    }

    /// 可取消的严格造面。已请求取消时在开始检查输入前返回 `Cancelled`。
    pub fn from_directed_boundaries_with_cancel(
        contours: &[&[DirectedFragment]], cancel: CancellationToken<'_>,
    ) -> Result<Self> {
        let control = core::mem::size_of::<([&[&[DirectedFragment]]; 2], [Result<Self>; 2], CancellationToken<'_>, u64)>() as u64;
        publish_integer_contours(contours, None, cancel, control).map(Self)
    }

    /// 按显式填充规则解释一批有向线弧轮廓，返回已检的二维正则区域。
    ///
    /// 每条轮廓必须非空、按所给顺序精确连续且闭合。允许自交、相切、重绕和折返，
    /// 全部来源出现参与绕数。空批次得到空区域，孤立点和无面积边不进入输出。
    /// 输入坐标和错误见 [`DirectedFragment`]。内部求交、选面与发布全程保持精确。
    pub fn from_filled_contours(contours: &[&[DirectedFragment]], rule: FillRule) -> Result<Self> {
        Self::from_filled_contours_with_cancel(contours, rule, CancellationToken::empty())
    }

    /// 可取消的显式填充。已请求取消时在开始检查输入前返回 `Cancelled`。
    pub fn from_filled_contours_with_cancel(
        contours: &[&[DirectedFragment]], rule: FillRule, cancel: CancellationToken<'_>,
    ) -> Result<Self> {
        let control = core::mem::size_of::<([&[&[DirectedFragment]]; 2], [Result<Self>; 2], [FillRule; 2], CancellationToken<'_>, u64)>() as u64;
        publish_integer_contours(contours, Some(rule), cancel, control).map(Self)
    }

    /// 读取当前区域的规范顶点数。
    pub fn point_count(&self) -> usize { self.0.point_count() }
    /// 读取当前区域的有向边数。
    pub fn edge_count(&self) -> usize { self.0.edge_count() }
    /// 当前有界区域无材料时为真。空区域的完整边界为空。
    pub fn is_empty(&self) -> bool { self.edge_count() == 0 }
    /// 读取当前区域的闭合边界游走数。
    pub fn walk_count(&self) -> usize { self.0.walk_count() }
    /// 读取内部、孔及无界外部的分量总数。
    pub fn component_count(&self) -> usize { self.0.component_count() }

    /// 按当前区域的点号借出精确坐标。越界返回 `None`。
    pub fn point(&self, index: usize) -> Option<RegionPoint<'_>> { self.0.point(index) }
    /// 按当前区域的边号读取端点、载体、后继及两侧分量。越界返回 `None`。
    pub fn edge(&self, index: usize) -> Option<RegionEdge<'_>> { self.0.edge(index) }
    /// 按当前区域的游走号读取闭合游走。越界返回 `None`。
    pub fn walk(&self, index: usize) -> Option<RegionWalk<'_>> { self.0.walk(index) }
    /// 按当前区域的分量号读取类别及成员，0 为无界外部。越界返回 `None`。
    pub fn component(&self, index: usize) -> Option<RegionComponent<'_>> {
        self.0.component(index)
    }
}
