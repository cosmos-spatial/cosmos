use super::{MeasureCost, PublishedWireLength, entry, geometry, source::Source};
use crate::{
    LineProjectionFrameView, ProjectedInterval, PublishedLineProjection,
    error::{capacity_error, observe, rejected, require},
};
use core::mem::size_of;
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::QuadraticInputLimbs;
use cosmos_numeric::{IntegerSign, dyadic::{DyadicContext, DyadicInterval}};

impl PublishedLineProjection {
    /// 量取投影实际占用总长。返回自持纳米闭区间，宽度至多 2^-width_bits。
    /// 空集和纯孤点为精确零，重叠只计一次，不跨越间隙。
    pub fn measure_length(&self, width_bits: u32) -> Result<PublishedWireLength> {
        self.measure_length_with_cancel(width_bits, CancellationToken::empty())
    }

    /// 可取消的占用长度。只在本次同步调用内借用投影和取消状态。
    pub fn measure_length_with_cancel(
        &self, width_bits: u32, cancel: CancellationToken<'_>,
    ) -> Result<PublishedWireLength> {
        self.measure_length_with_cost(width_bits, cancel).map(|(value, _)| value)
    }

    /// 同时返回完整受控成本。每轮 O(N+1) 次区间算术，另计输入幅值和精度。
    /// N 是投影区间数，含单点。输入只读，暂存独占，预算、容量或取消失败不交付结果。
    pub fn measure_length_with_cost(
        &self, width_bits: u32, cancel: CancellationToken<'_>,
    ) -> Result<(PublishedWireLength, MeasureCost)> {
        let fixed = size_of::<(
            [&Self; 3], [u32; 3], [CancellationToken<'_>; 3], [Result<(PublishedWireLength, MeasureCost)>; 3],
        )>() as u64;
        measure_projection(self, width_bits, cancel, fixed)
    }
}

/// 从完整已核投影读取实际占用。outer 是库内调用方仍活的外层计量。
pub fn measure_projection(
    image: &PublishedLineProjection, requested: u32, cancel: CancellationToken<'_>, outer: u64,
) -> Result<(PublishedWireLength, MeasureCost)> {
    let (words, cost) = entry::measure(Source::Projection(image), requested, cancel, outer)?;
    Ok((PublishedWireLength(words), cost))
}

pub(super) fn control(outer: u64) -> Result<u64> {
    // 原度量路径覆盖通用证据、暂存、编码与移交。追加帧及行解码、两式同时存活的界。
    let local = size_of::<(
        [Result<LineProjectionFrameView<'_>>; 3], [Result<ProjectedInterval<'_>>; 4],
        [QuadraticInputLimbs<'_>; 6], [DyadicInterval<'_>; 12],
        [Result<(PublishedWireLength, MeasureCost)>; 2], [usize; 12],
    )>() as u64;
    outer.checked_add(local).ok_or_else(capacity_error)
}

/// 已核闭区间互不相接。对 P(t)=O+td，长度为 ‖d‖·Σ(b−a)。
/// 端点可在不同二次域。已知 b≥a，故可将外包与非负半轴相交。
/// 从源重新读取得到第二式，两个外包都收敛后按合并宽度验收。
pub(super) fn length<'l>(
    image: &PublishedLineProjection, ctx: &DyadicContext<'l, '_>, cancel: CancellationToken<'_>,
) -> Result<DyadicInterval<'l>> {
    let mut total = ctx.zero();
    let mut positive = false;
    for i in 0..image.interval_count() {
        observe(cancel)?;
        let row = image.interval(i).ok_or_else(rejected)?;
        if row.is_point { continue; }
        positive = true;
        let [a, b] = geometry::point(ctx, [row.start.into(), row.end.into()])?;
        let span = ctx.intersect_nonnegative(ctx.sub(&b, &a)?, None)?;
        total = ctx.add(&total, &span)?;
    }
    if positive {
        let d = geometry::rational_point(ctx, image.frame()?.direction.map(Into::into))?;
        total = ctx.mul(&total, &geometry::norm(ctx, &d)?)?;
    }
    let check = by_axes(image, ctx, cancel)?;
    enclose(ctx, total, check)
}

/// 逆序按两轴取 b·dᵢ−a·dᵢ，逐段求模。锚在同一轴上相消。
/// 不沿用正向计算的差值、方向模长或小计。单点无需解码方向。
fn by_axes<'l>(
    image: &PublishedLineProjection, ctx: &DyadicContext<'l, '_>, cancel: CancellationToken<'_>,
) -> Result<DyadicInterval<'l>> {
    let mut sum = ctx.zero();
    let mut direction = None;
    for i in (0..image.interval_count()).rev() {
        observe(cancel)?;
        let row = image.interval(i).ok_or_else(rejected)?;
        if row.is_point { continue; }
        let d = match &direction {
            Some(value) => value,
            None => direction.insert(geometry::rational_point(ctx, image.frame()?.direction.map(Into::into))?),
        };
        let [b, a] = geometry::point(ctx, [row.end.into(), row.start.into()])?;
        let axis = |u| ctx.sub(&ctx.mul(&b, u)?, &ctx.mul(&a, u)?);
        let piece = geometry::norm(ctx, &[axis(&d[0])?, axis(&d[1])?])?;
        sum = ctx.add(&sum, &piece)?;
    }
    Ok(sum)
}

/// 在同一格上精确相减。两个闭包围不交即拒绝，接触则允许。
pub(super) fn enclose<'l>(
    ctx: &DyadicContext<'l, '_>, primary: DyadicInterval<'l>, check: DyadicInterval<'l>,
) -> Result<DyadicInterval<'l>> {
    let diff = ctx.sub(&primary, &check)?;
    require(!matches!(diff.lower().0, IntegerSign::Positive) && !matches!(diff.upper().0, IntegerSign::Negative))?;
    ctx.hull(primary, check)
}
