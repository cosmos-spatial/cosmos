use crate::{CancellationToken, Region, Result, WireSet};
use cosmos_region_boundary_checker::{measure_published_region, measure_published_wire};
use core::mem::size_of;

pub use cosmos_region_boundary_checker::{
    MeasureCost, MeasureInterval, MeasureUnit, PublishedRegionMeasure as RegionMeasure,
    PublishedWireLength as WireLength,
};

impl Region {
    /// 返回已发布闭材料的面积和全部边界长度，包括孔的边界。
    ///
    /// 两闭区间都包住真实值，区间宽度各自至多 2^-width_bits，单位分别为 nm²、nm。
    /// 返回二进有向界的完整幅值，释放原几何后仍可读取。解析圆弧保持实际扫角，
    /// 同一游走的孔弧按真实方向贡献面积。空区域的两个区间均为精确零。
    pub fn measure(&self, width_bits: u32) -> Result<RegionMeasure> {
        self.measure_with_cancel(width_bits, CancellationToken::empty())
    }

    /// 可取消的度量。观察到取消、预算不足或表示容量不足时，返还本次工作集并结束。
    /// 次轮增加内部精度，直到满足两个实际宽度。无共享可写数值工作区。
    pub fn measure_with_cancel(&self, width_bits: u32, cancel: CancellationToken<'_>) -> Result<RegionMeasure> {
        self.measure_with_cost(width_bits, cancel).map(|(value, _)| value)
    }

    /// 同时返回本次调用的实际受控成本。E 为已发布边数，各精度轮次做 O(E) 次固定数目的
    /// 区间运算。普通弧反正切的复杂度另外随工作小数位数增长，详见度量模块合同。
    /// 成本包含借用的完整冻结几何和本次账目内的暂存及结果。
    pub fn measure_with_cost(&self, width_bits: u32, cancel: CancellationToken<'_>) -> Result<(RegionMeasure, MeasureCost)> {
        measure_published_region(&self.0, width_bits, cancel, control::<Self, RegionMeasure>())
    }
}

impl crate::AlgebraicRegion {
    /// 有证面积和全边界总长。孔从面积扣除，孔壁计入长度。空区域二者均为精确零。
    /// 直接按真实代数端点和解析弧积分，单位分别为 nm² 和 nm，绝对宽度各至多 2^-width_bits。
    pub fn measure(&self, width_bits: u32) -> Result<RegionMeasure> {
        self.measure_with_cancel(width_bits, CancellationToken::empty())
    }

    /// 自持区间可在源释放后读取。取消、预算、容量或核验失败均无部分结果。
    pub fn measure_with_cancel(&self, width_bits: u32, cancel: CancellationToken<'_>) -> Result<RegionMeasure> {
        self.measure_with_cost(width_bits, cancel).map(|(value, _)| value)
    }

    /// 同时给出受控峰值和精度轮数。逐片积分，未走整圆合算，合算次数为零。
    pub fn measure_with_cost(&self, width_bits: u32, cancel: CancellationToken<'_>) -> Result<(RegionMeasure, MeasureCost)> {
        cosmos_region_boundary_checker::measure_algebraic_region(
            &self.0, width_bits, cancel, control::<Self, RegionMeasure>(),
        )
    }
}

impl crate::ErosionCurves {
    /// 度量内缩余曲或交集接触曲段的支撑总长，单位 nm，绝对宽度至多 2^-width_bits。
    /// 共用端点不增加长度。空曲段集返回精确零。
    pub fn measure_length(&self, width_bits: u32) -> Result<WireLength> {
        self.measure_length_with_cancel(width_bits, CancellationToken::empty())
    }

    /// 可取消的解析曲段长度。失败时不交付部分结果。
    pub fn measure_length_with_cancel(&self, width_bits: u32, cancel: CancellationToken<'_>) -> Result<WireLength> {
        self.measure_length_with_cost(width_bits, cancel).map(|(value, _)| value)
    }

    /// 同时给出实际借用和受控工作集成本。成功后结果独立于本曲段集。
    pub fn measure_length_with_cost(
        &self, width_bits: u32, cancel: CancellationToken<'_>,
    ) -> Result<(WireLength, MeasureCost)> {
        cosmos_region_boundary_checker::measure_algebraic_curves(
            &self.0, width_bits, cancel, control::<Self, WireLength>(),
        )
    }
}

impl WireSet {
    /// 返回线集一维几何支撑总长的有证闭区间，单位为 nm，绝对宽度至多 2^-width_bits。
    /// 支撑的重叠、回走只计一次。孤立的共享端点贡献零，无需构造面。
    /// 结果保存精确二进有向界，原几何与暂存释放后仍可读取。
    pub fn measure_length(&self, width_bits: u32) -> Result<WireLength> {
        self.measure_length_with_cancel(width_bits, CancellationToken::empty())
    }

    /// 可取消的支撑总长。观察到取消、预算或者表示容量不足时清理本次工作集。
    pub fn measure_length_with_cancel(&self, width_bits: u32, cancel: CancellationToken<'_>) -> Result<WireLength> {
        self.measure_length_with_cost(width_bits, cancel).map(|(value, _)| value)
    }

    /// 同时返回实际受控成本。每轮按已签发边号逐边消费，幅值工作随输入及精度变化。
    pub fn measure_length_with_cost(&self, width_bits: u32, cancel: CancellationToken<'_>) -> Result<(WireLength, MeasureCost)> {
        measure_published_wire(&self.0, width_bits, cancel, control::<Self, WireLength>())
    }
}

fn control<T, R>() -> u64 {
    size_of::<([&T; 3], [u32; 3], [CancellationToken<'_>; 3], [Result<(R, MeasureCost)>; 3])>() as u64
}
