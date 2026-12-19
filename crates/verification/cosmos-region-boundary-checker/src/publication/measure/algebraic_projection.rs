//! 对已核代数投影计长。两式各自重读局部表达式，不复用参数差或方向模。
#[cfg(test)]
mod tests;

use super::{MeasureCost, PublishedWireLength, algebraic::scalar, entry, geometry, projection, source::Source};
use crate::{
    AlgebraicProjectedInterval, AlgebraicProjectedScalar, AlgebraicProjectionFrameView, PublishedAlgebraicProjection,
    error::{capacity_error,observe,rejected},
};
use core::mem::size_of;
use cosmos_foundation::{CancellationToken,Result};
use cosmos_numeric::dyadic::{DyadicContext,DyadicInterval};
use cosmos_region_boundary::line_projection::occupied_length;
use cosmos_runtime::ResourceLedger;

impl PublishedAlgebraicProjection {
    /// @brief 量取去重后的实际占用总长，单位纳米，结果闭区间宽度不超过 2^-width_bits。
    /// @post 间隙与孤点不贡献长度。空集为精确零，取得结果后可释放投影。
    /// @complexity 每轮按闭区间及两端可达节点总数做线性次区间运算，另计幅值及工作位长。
    /// @thread_safety 同步借用，数值暂存独占，容量、预算或取消失败无部分结果。
    pub fn measure_length(&self, width_bits: u32) -> Result<PublishedWireLength> {
        self.measure_length_with_cancel(width_bits,CancellationToken::empty())
    }

    /// 可取消的代数投影计长。正分母未分离或最终外包过宽时整轮细化。
    pub fn measure_length_with_cancel(
        &self, width_bits: u32, cancel: CancellationToken<'_>,
    ) -> Result<PublishedWireLength> {
        self.measure_length_with_cost(width_bits,cancel).map(|(length,_)| length)
    }

    /// 同时给出借入字节、受控峰值、实际结果费用、全部区间数及细化轮数。
    pub fn measure_length_with_cost(
        &self, width_bits: u32, cancel: CancellationToken<'_>,
    ) -> Result<(PublishedWireLength,MeasureCost)> {
        measure_algebraic_projection(self,width_bits,cancel,0)
    }
}

/// 同一有证计长入口。外层保留句柄登记、输出与转换费用，投影及取消状态由本层计入。
pub fn measure_algebraic_projection(
    image: &PublishedAlgebraicProjection, width_bits: u32, cancel: CancellationToken<'_>, outer: u64,
) -> Result<(PublishedWireLength,MeasureCost)> {
    let (words,cost) = entry::measure(Source::AlgebraicProjection(image),width_bits,cancel,outer)?;
    Ok((PublishedWireLength(words),cost))
}

pub(super) fn control(outer: u64) -> Result<u64> {
    let local = size_of::<(
        [&DyadicContext<'_, '_>;6], [&ResourceLedger;4], [AlgebraicProjectedScalar<'_>;4],
        [&PublishedAlgebraicProjection;6], [CancellationToken<'_>;8], [u32;8], [usize;20],
        [AlgebraicProjectedInterval<'_>;6], [AlgebraicProjectionFrameView<'_>;4],
        [Result<(PublishedWireLength,MeasureCost)>;4], [Option<DyadicInterval<'_>>;28],
    )>() as u64;
    outer.checked_add(local).and_then(|x| x.checked_add(AlgebraicProjectedScalar::enclosure_control()))
        .ok_or_else(capacity_error)
}

type Pair<'l> = [DyadicInterval<'l>;2];

fn direction<'l>(image: &PublishedAlgebraicProjection, ctx: &DyadicContext<'l,'_>) -> Result<Pair<'l>> {
    let [x,y] = image.frame()?.direction;
    Ok([scalar::rational(ctx,x)?,scalar::rational(ctx,y)?])
}

/// @brief 正向累加参数宽度后乘 ‖d‖，反向按独立的逐段位移复核。
/// @pre 原帧和严格分离的区间已签发。ctx 与账、取消状态都来自同一轮。
/// @post 两外包须相交，取联合外包再按总宽度验收。正分母未分离则返回 None。
/// @complexity 每轮两遍区间目录，各端点重放两次。峰值按最大单端点和当前位长计。
/// @thread_safety 不保留跨端点或跨轮的表达式与幅值。
pub(super) fn length<'l>(
    image: &PublishedAlgebraicProjection, ctx: &DyadicContext<'l,'_>,
    ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<Option<DyadicInterval<'l>>> {
    let Some(sum) = occupied_length(ctx,image.interval_count(),cancel,|i| {
        let row = image.interval(i).ok_or_else(rejected)?;
        Ok(([row.start,row.end],row.is_point))
    },|end| end.enclose_terms(ctx,ledger,cancel),|| direction(image,ctx))?
    else { return Ok(None); };
    let Some(check) = displacements(image,ctx,ledger,cancel)? else { return Ok(None); };
    Ok(Some(projection::enclose(ctx,sum,check)?))
}

/// 每次从原始分子与分母重建带符号的 t，再分轴取两点之差。锚坐标逐轴相消。
fn displacements<'l>(
    image: &PublishedAlgebraicProjection, ctx: &DyadicContext<'l,'_>,
    ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<Option<DyadicInterval<'l>>> {
    let parameter = |x: AlgebraicProjectedScalar<'_>| -> Result<Option<DyadicInterval<'l>>> {
        let [n,d] = x.enclose_terms(ctx,ledger,cancel)?;
        let Some(inv) = scalar::reciprocal(ctx,&d)? else { return Ok(None); };
        Ok(Some(ctx.mul(&n,&inv)?))
    };
    let mut vector = None;
    let mut total = ctx.zero();
    for i in (0..image.interval_count()).rev() {
        observe(cancel)?;
        let row = image.interval(i).ok_or_else(rejected)?;
        if row.is_point { continue; }
        let d = match &vector {
            Some(d) => d,
            None => vector.insert(direction(image,ctx)?),
        };
        let Some(b) = parameter(row.end)? else { return Ok(None); };
        let Some(a) = parameter(row.start)? else { return Ok(None); };
        let axis = |u| ctx.sub(&ctx.mul(&b,u)?,&ctx.mul(&a,u)?);
        let piece = geometry::norm(ctx,&[axis(&d[0])?,axis(&d[1])?])?;
        total = ctx.add(&total,&piece)?;
    }
    Ok(Some(total))
}
