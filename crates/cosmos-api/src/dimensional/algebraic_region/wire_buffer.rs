use super::{AlgebraicRegion,CancellationToken,Result};
use crate::WireSet;
use cosmos_region_boundary_checker::buffer_published_wire;
use core::mem::size_of;

impl WireSet {
    /// 与指定半径的闭圆盘作精确二维正缓冲。半径单位为 nm。
    /// 半径为零时没有二维材料。结果保留解析圆弧，并可在源线网释放后继续使用。
    pub fn buffer(&self,radius_nm:u32)->Result<AlgebraicRegion> {
        self.buffer_with_cancel(radius_nm,CancellationToken::empty())
    }

    /// 可取消的闭圆盘缓冲。采用一次共同排列，最终取消发生在暂存归还之后。
    pub fn buffer_with_cancel(&self,radius_nm:u32,cancel:CancellationToken<'_>)->Result<AlgebraicRegion> {
        apply(self,2*u64::from(radius_nm),cancel)
    }

    /// 按整纳米直径缓冲。奇数直径使用精确的半纳米半径。
    pub fn buffer_by_diameter(&self,diameter_nm:u32)->Result<AlgebraicRegion> {
        self.buffer_by_diameter_with_cancel(diameter_nm,CancellationToken::empty())
    }

    /// 可取消的指定直径缓冲。
    pub fn buffer_by_diameter_with_cancel(&self,diameter_nm:u32,cancel:CancellationToken<'_>)->Result<AlgebraicRegion> {
        apply(self,u64::from(diameter_nm),cancel)
    }
}

fn apply(source:&WireSet,twice_radius:u64,cancel:CancellationToken<'_>)->Result<AlgebraicRegion> {
    let control=size_of::<([Result<AlgebraicRegion>;4],[CancellationToken<'_>;4],[u64;4],[&WireSet;4])>() as u64;
    buffer_published_wire(&source.0,twice_radius,cancel,control).map(AlgebraicRegion)
}
