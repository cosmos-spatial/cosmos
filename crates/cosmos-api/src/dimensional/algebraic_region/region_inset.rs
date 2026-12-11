use super::{AlgebraicBoundaryPieceView,AlgebraicRegion,AlgebraicScalarView,CancellationToken,Region,Result};
use cosmos_region_boundary_checker::{
    PublishedErosion,PublishedErosionCurves,PublishedErosionPoints,erode_published_region,
};
use core::mem::size_of;

/// 容得下闭圆盘的全部精确中心，分为二维材料、余曲线和孤立点。
/// 每一部分独立持有数值。余曲线是闭的，端点可以接触面积。
pub struct AlgebraicInset {
    pub area:AlgebraicRegion,
    pub curves:ErosionCurves,
    pub points:ErosionPoints,
}

/// 未被二维闭包覆盖的余开曲线及其闭端点。
pub struct ErosionCurves(pub(crate) PublishedErosionCurves);

impl ErosionCurves {
    pub fn len(&self)->usize {self.0.len()}

    pub fn is_empty(&self)->bool {self.len()==0}

    /// 借出完整解析曲段。线段按精确端点全序定向，圆弧沿逆时针。
    pub fn piece(&self,index:usize)->Option<AlgebraicBoundaryPieceView<'_>> {self.0.piece(index)}
}

/// 未被二维材料及余曲线闭包纳入的孤立点。
pub struct ErosionPoints(pub(crate) PublishedErosionPoints);

impl ErosionPoints {
    pub fn len(&self)->usize {self.0.len()}

    pub fn is_empty(&self)->bool {self.len()==0}

    /// 按精确横纵坐标全序借出孤立点的两轴数值。
    pub fn point(&self,index:usize)->Option<[AlgebraicScalarView<'_>;2]> {self.0.point(index)}
}

impl AlgebraicRegion {
    /// 求闭圆盘中心集的二维正则化。零半径保留原闭材料。
    pub fn inset_region(source:&Region,radius_nm:u32)->Result<Self> {
        Self::inset_region_with_cancel(source,radius_nm,CancellationToken::empty())
    }

    /// 可取消的二维正则内缩。仅剩曲线或点时返回空区域。
    pub fn inset_region_with_cancel(source:&Region,radius_nm:u32,cancel:CancellationToken<'_>)->Result<Self> {
        apply(source,radius_nm,true,cancel).map(|value|value.area)
    }

    /// 求闭圆盘中心的普通集合，独立返回面积、余曲线及孤立点。
    pub fn inset_region_ordinary(source:&Region,radius_nm:u32)->Result<AlgebraicInset> {
        Self::inset_region_ordinary_with_cancel(source,radius_nm,CancellationToken::empty())
    }

    /// 可取消的普通闭圆盘内缩。半径以整纳米计，三部分经共同终裁后一次移交。
    pub fn inset_region_ordinary_with_cancel(
        source:&Region,radius_nm:u32,cancel:CancellationToken<'_>,
    ) -> Result<AlgebraicInset> {
        apply(source,radius_nm,false,cancel)
    }
}

fn apply(source:&Region,radius:u32,regular:bool,cancel:CancellationToken<'_>)->Result<AlgebraicInset> {
    let outer=size_of::<([Result<AlgebraicInset>;4],[PublishedErosion;2],[CancellationToken<'_>;4],[&Region;3],[u32;3])>() as u64;
    let PublishedErosion {area,curves,points}=erode_published_region(&source.0,radius,regular,cancel,outer)?;
    Ok(AlgebraicInset {area:AlgebraicRegion(area),curves:ErosionCurves(curves),points:ErosionPoints(points)})
}
