//! C 调用的代数投影。调用方已从驻留账移交实际操作数和输入幅值，仍含取消状态。
//! 下层按真实持有者去重，准入前合并外层控制，只有核验成功的结果进入句柄登记。
//! 输入只借至同步返回。沿用代数投影的精确值、复杂度、退化及失败合同。
#[cfg(test)]
mod tests;

use super::{with_control, with_state_covered};
use crate::{
    AlgebraicProjectedScalar as Parameter, AlgebraicProjection as Image, AlgebraicRegion,
    CancellationToken, LineProjectionCost, LineProjectionFrame, MeasureCost, Result, WireLength,
};
use core::{cmp::Ordering, mem::size_of};
use cosmos_region_boundary_checker::{self as region, algebraic_projection_ops as ops};

// 取消状态的实际字节移入内核，C 上下文对取消源的引用控制仍归外层。
const CONTROL: usize = size_of::<(
    [&AlgebraicRegion;4], [LineProjectionFrame<'_>;5], [&Image;8], [Parameter<'_>;8],
    [CancellationToken<'_>;6], [usize;24], [Result<Image>;4], [Result<Ordering>;4],
    [Result<(Image,LineProjectionCost)>;4], [Result<(Option<Ordering>,LineProjectionCost)>;4],
    [Result<WireLength>;4], [Result<(WireLength,MeasureCost)>;4],
)>();
const _: () = assert!(size_of::<AlgebraicRegion>() == size_of::<region::PublishedAlgebraicRegion>());

fn fixed(outer: u64, cancel: CancellationToken<'_>) -> Result<u64> {
    with_control(with_state_covered(outer,cancel)?,CONTROL)
}

const SECTION_CONTROL: usize = size_of::<[crate::RegionRef<'_>;4]>();

/// 闭材料与整条有理直线相交。外层仅移交实际材料借用、帧幅值和一份取消状态。
pub fn section(
    source: crate::RegionRef<'_>, frame: LineProjectionFrame<'_>, outer: u64, cancel: CancellationToken<'_>,
) -> Result<Image> {
    let fixed = with_control(fixed(outer,cancel)?,SECTION_CONTROL)?;
    crate::line_projection::section(source,frame,fixed,cancel).map(|v| v.0)
}

/// 从代数区域真实边界投影。锚和非零方向均为规范有理数。
pub fn project(
    source: &AlgebraicRegion, frame: LineProjectionFrame<'_>, outer: u64, cancel: CancellationToken<'_>,
) -> Result<Image> {
    region::project_published_algebraic_region(&source.0,frame,cancel,fixed(outer,cancel)?).map(|v| v.0)
}

/// 按原报告同时借用全部成员。outer 仍含调用方枚举外壳，不含实际 SDK 成员。
/// 支持代数分维报告及余部、凸内缩各维度和独立点线。按值点线无需从原槽扣减。
pub fn project_parts(
    source: crate::AlgebraicDistanceGeometry<'_>, frame: LineProjectionFrame<'_>, outer: u64,
    cancel: CancellationToken<'_>,
) -> Result<Image> {
    let local = size_of::<[crate::AlgebraicDistanceGeometry<'_>;4]>();
    let outer = with_control(fixed(outer,cancel)?,local)?;
    crate::line_projection::project_parts(source,frame,outer,cancel).map(|v| v.0)
}

/// 原投影的帧和端点同属一个分配，转交持有者后由内核统一计入。精确转写，原件仍有效。
pub fn from_ordinary(
    source: &crate::LineProjection, outer: u64, cancel: CancellationToken<'_>,
) -> Result<Image> {
    ops::from_ordinary(source,cancel,fixed(outer,cancel)?).map(|v| v.0)
}

/// 同一直线换帧，反向时区间逆序。空集也检查两线重合。
pub fn reframe(
    image: &Image, frame: LineProjectionFrame<'_>, outer: u64, cancel: CancellationToken<'_>,
) -> Result<Image> {
    ops::reframe(image,frame,cancel,fixed(outer,cancel)?).map(|v| v.0)
}

/// 比较端点参数数值，跨帧时不表示平面位置关系。
pub fn compare(
    a: Parameter<'_>, b: Parameter<'_>, outer: u64, cancel: CancellationToken<'_>,
) -> Result<Ordering> {
    ops::compare_parameters(a,b,cancel,fixed(outer,cancel)?)
}

/// 比较端点参数和有符号整数。
pub fn compare_integer(
    a: Parameter<'_>, value: i64, outer: u64, cancel: CancellationToken<'_>,
) -> Result<Ordering> {
    ops::compare_integer(a,value,cancel,fixed(outer,cancel)?)
}

/// 同帧闭并，相接区间合并。
pub fn unite(a: &Image, b: &Image, outer: u64, cancel: CancellationToken<'_>) -> Result<Image> {
    ops::unite(a,b,cancel,fixed(outer,cancel)?).map(|v| v.0)
}

/// 同帧普通闭交，保留单点接触。
pub fn intersect(a: &Image, b: &Image, outer: u64, cancel: CancellationToken<'_>) -> Result<Image> {
    ops::intersect(a,b,cancel,fixed(outer,cancel)?).map(|v| v.0)
}

/// 同帧投影之间的实际最短距离与整纳米限值判序。空输入无最近对。
pub fn compare_gap(
    a: &Image, b: &Image, limit_nm: u64, outer: u64, cancel: CancellationToken<'_>,
) -> Result<Option<Ordering>> {
    ops::compare_gap(a,b,limit_nm,cancel,fixed(outer,cancel)?).map(|v| v.0)
}

/// 同帧最短段，按参数破并列。任一为空仍产生同帧空投影。
pub fn closest_span(a: &Image, b: &Image, outer: u64, cancel: CancellationToken<'_>) -> Result<Image> {
    ops::closest_span(a,b,cancel,fixed(outer,cancel)?).map(|v| v.0)
}

/// 量取物理占用总长。空集及单点精确为零，宽度上界 2^-width_bits nm。
pub fn measure(
    image: &Image, width_bits: u32, outer: u64, cancel: CancellationToken<'_>,
) -> Result<WireLength> {
    region::measure_algebraic_projection(image,width_bits,cancel,fixed(outer,cancel)?).map(|v| v.0)
}
