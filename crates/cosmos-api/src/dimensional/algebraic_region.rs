use crate::{CancellationToken, Point, Region, Result};
use cosmos_region_boundary_checker::PublishedAlgebraicRegion;
pub use cosmos_region_boundary_checker::{
    AlgebraicArcView,AlgebraicBoundaryPieceView,AlgebraicRationalView,AlgebraicScalarPart,AlgebraicScalarView,
    AlgebraicSegmentView,
    AlgebraicArc, AlgebraicBoundaryPiece, AlgebraicClosedSegment, AlgebraicCoordinate, AlgebraicPoint,
    AlgebraicSegment,
};
use core::mem::size_of;

mod boolean;
pub(crate) mod construct;
pub(crate) mod inset;
mod location;
mod operands;
mod ordinary;
mod region_inset;
mod wire_buffer;

pub use inset::ConvexInset;
pub use location::AlgebraicPointLocation;
pub use operands::AlgebraicOperands;
pub use ordinary::{AlgebraicContactCurves, AlgebraicIsolatedPoints, AlgebraicOrdinaryIntersection};
pub use region_inset::{AlgebraicInset,ErosionCurves,ErosionPoints};

/// 自持的精确代数区域。完整解析边界可在构造输入销毁后反复读取。
pub struct AlgebraicRegion(pub(crate) PublishedAlgebraicRegion);

impl AlgebraicRegion {
    /// 与半径为整纳米的闭圆盘作精确 Minkowski 和，输出完整解析边界。
    /// 旧域边界中的非凸轮廓、多分量与孔按真实闭材料解释。
    /// 已检结果共享原料的不可变页，供直接外扩量测使用。
    pub fn offset_region(source:&Region,radius_nm:u32) -> Result<Self> {
        Self::offset_region_with_cancel(source,radius_nm,CancellationToken::empty())
    }

    /// 可取消的一般闭圆盘外扩。成功结果可以独立于源区域存活。
    pub fn offset_region_with_cancel(source:&Region,radius_nm:u32,cancel:CancellationToken<'_>) -> Result<Self> {
        cosmos_region_boundary_checker::offset_published_region(&source.0,radius_nm,cancel).map(Self)
    }

    /// 按实际游走顺序读取完整解析片段。一般精确参数的幅值借自当前结果。
    pub fn boundary_piece_view(&self,index:usize) -> Option<AlgebraicBoundaryPieceView<'_>> {
        self.0.piece_view(index)
    }

    /// 实际闭游走数。孔及不相接材料可分别有各自游走。
    pub fn boundary_walk_count(&self) -> usize {
        self.0.general_walk_count().unwrap_or(usize::from(!self.is_empty()))
    }

    /// 返回该片段的游走编号与同一游走的后继片段编号。越界返回 None。
    pub fn boundary_piece_topology(&self,index:usize) -> Option<(usize,usize)> {
        self.0.piece_topology(index)
    }
    /// 二维正则内缩。退化至点、线段或消失时返回代数空区域。
    pub fn inset_convex_polygon(vertices: &[Point], radius_nm: u32) -> Result<Self> {
        Self::inset_convex_polygon_with_cancel(vertices, radius_nm, CancellationToken::empty())
    }

    /// 可取消的二维正则内缩。
    pub fn inset_convex_polygon_with_cancel(
        vertices: &[Point], radius_nm: u32, cancel: CancellationToken<'_>,
    ) -> Result<Self> {
        let inset = Self::inset_convex_polygon_ordinary_with_cancel(vertices, radius_nm, cancel)?;
        Ok(match inset {
            ConvexInset::Area(region) => region,
            _ => Self(PublishedAlgebraicRegion::empty()),
        })
    }

    /// @brief 返回能使半径给定的闭圆盘完全落入原凸多边形的全部圆心。
    /// @pre 输入顶点、隐式闭合和精确域与凸外扩相同。半径为非负整纳米。
    /// @return 空、唯一点、非零闭线段或有面积的代数区域。半径为零时精确保留原多边形。
    /// @complexity N 次输入出现，O(N log(N+1)) 次精确比较，动态空间 O(N)。
    pub fn inset_convex_polygon_ordinary(vertices: &[Point], radius_nm: u32) -> Result<ConvexInset> {
        Self::inset_convex_polygon_ordinary_with_cancel(vertices, radius_nm, CancellationToken::empty())
    }

    /// 可取消的普通闭圆盘内缩。
    pub fn inset_convex_polygon_ordinary_with_cancel(
        vertices: &[Point], radius_nm: u32, cancel: CancellationToken<'_>,
    ) -> Result<ConvexInset> {
        inset::inset(vertices, radius_nm, cancel)
    }

    /// @brief 计算满维简单凸多边形与闭圆盘的精确 Minkowski 和。
    /// @param vertices P0 点按任一方向顺序排列，末点与首点隐式连边。允许轮换和同向
    /// 共线细分。拒绝重复点、折返、多圈、自交、非凸及非满维输入。
    /// @param radius_nm 非负半径，单位为整纳米。零半径保持原闭多边形。
    /// @return 几何不满足输入合同返回 `ContractMismatch`，超过一千万次点出现返回
    /// `InputSizeExceeded`。取消、资源及表示容量错误按各自类别返回。
    /// @post 返回单条按材料在左定向的完整闭边界，线段载线与圆弧端点保持精确。
    /// @complexity N 为输入出现数，M 为保留的凸角数。时间 O(N)，动态空间 O(M)。
    pub fn offset_convex_polygon(vertices: &[Point], radius_nm: u32) -> Result<Self> {
        Self::offset_convex_polygon_with_cancel(vertices, radius_nm, CancellationToken::empty())
    }

    /// 可取消的精确闭圆盘外扩。调用开始和最后发布前均观察取消，失败无部分结果。
    pub fn offset_convex_polygon_with_cancel(
        vertices: &[Point], radius_nm: u32, cancel: CancellationToken<'_>,
    ) -> Result<Self> {
        construct::publish(vertices, Some(radius_nm), cancel, 0).map(Self)
    }

    /// 返回当前边界的曲段数。
    pub fn boundary_piece_count(&self) -> usize { self.0.piece_count() }

    /// 当前区域是否为空集。
    pub fn is_empty(&self) -> bool { self.boundary_piece_count() == 0 }

    /// 有闭圆盘外扩量测依据时返回构造所用的整纳米半径，含零半径及空源外扩。
    /// 适用于 `offset_region` 和 `offset_convex_polygon` 的直接返回值。
    pub fn disk_offset_measurement_radius_nm(&self) -> Option<u32> {
        self.0.disk_offset_measurement_radius_nm()
    }

    /// 按闭边界遍历顺序读取紧凑曲段。一般曲段返回 Expanded，可从同一编号取完整视图。
    pub fn boundary_piece(&self, index: usize) -> Option<AlgebraicBoundaryPiece> {
        self.0.piece(index)
    }

    /// 以整纳米 P0 查询点精确区分内部、边界和外部。
    pub fn locate(&self, point: Point) -> Result<AlgebraicPointLocation> {
        self.locate_with_cancel(point, CancellationToken::empty())
    }

    /// 可取消的整纳米点定位。按实际边界片段数及精确数值位长计量。
    pub fn locate_with_cancel(&self, point: Point, cancel: CancellationToken<'_>) -> Result<AlgebraicPointLocation> {
        self.locate_with_outer_control(point, cancel, 0)
    }

    pub(crate) fn locate_with_outer_control(
        &self, point: Point, cancel: CancellationToken<'_>, outer: u64,
    ) -> Result<AlgebraicPointLocation> {
        location::locate(&self.0, point, cancel, outer)
    }

    /// 尝试将整个区域无损转换为既有 `Region`。
    /// 实际非零直段的载线或实际解析弧的载圆超出旧域时为 `Ok(None)`。
    /// `Ok(Some(region))` 保留同一精确闭集合。容量、预算、申请失败及取消使用 `Err`。
    pub fn try_to_region(&self) -> Result<Option<Region>> {
        self.try_to_region_with_cancel(CancellationToken::empty())
    }

    /// 可取消的无损转换。输入和各级临时存储计入同一调用账目。
    pub fn try_to_region_with_cancel(&self, cancel: CancellationToken<'_>) -> Result<Option<Region>> {
        let control = size_of::<([&Self; 3], [CancellationToken<'_>; 3], [Result<Option<Region>>; 3], u64)>() as u64;
        self.0.to_region(cancel, control).map(|result| result.map(Region))
    }
}
