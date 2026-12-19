//! 代数投影的表示转换、端点局部表达式与参数判序。无跨调用的目录指针。
#[cfg(test)]
mod tests;

use super::{QUERY_CONTROL, check_spans};
use crate::{
    abi::Handle, context::Context, ffi::{Opaque, call, span, work}, object::Object,
    query::{ALGEBRAIC_COEFFICIENT, PROJECTION_VIEW_CONTROL, parameter, projected_interval},
    status::{ARGUMENT, RANGE, Result, Status, kernel},
    views::{DistanceNode, Scalar},
};
use cosmos_api::{AlgebraicProjectedScalar, bridge::algebraic_projection as ops};
use std::mem::size_of;

#[repr(C)]
pub(crate) struct Interval {
    roots: [[u32; 2]; 2],
    nodes: [u32; 2],
    is_point: u32,
    reserved: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct Endpoint {
    owner: Handle,
    row: u64,
    end: u32,
    reserved: u32,
}

const READ: u64 = QUERY_CONTROL + PROJECTION_VIEW_CONTROL + size_of::<[Endpoint; 6]>() as u64;
const COMPARE: u64 = READ + size_of::<i32>() as u64;
const TRANSFER: u64 = QUERY_CONTROL + size_of::<Handle>() as u64;

/// @brief 保留原帧和每个二次端点的精确值，生成独立代数投影。输入句柄仍有效。
/// @complexity N 行需要 O(N+1) 次精确运算，另计幅值、消元和表达式写出。
/// # Safety
/// 创建线程独占本 DLL 的存活上下文。out 对齐，独占可写一个句柄，与上下文及其存储
/// 分离。前件保持到同步返回。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_projection_to_algebraic(
    ctx: *mut Opaque, owner: Handle, out: *mut Handle,
) -> Status {
    // Safety：在创建结果前核验输出范围与输入归属，最后一次取消裁决和登记完成才写回。
    unsafe { work(ctx, |context| {
        check_spans(ctx, &[span(out, 1)?])?;
        context.outer(0, TRANSFER)?;
        let object = context.get(owner)?;
        let Object::Projection(source) = object else { return Err(crate::status::HANDLE); };
        context.has_room()?;
        let outer = context.outer(object.borrowed(None)?, TRANSFER)?;
        let image = ops::from_ordinary(source, outer, context.cancel()).map_err(kernel)?;
        out.write(context.publish_work(Object::AlgebraicProjection(image), TRANSFER)?);
        Ok(())
    }) }
}

impl Endpoint {
    fn get(self, context: &Context) -> Result<(&Object, AlgebraicProjectedScalar<'_>)> {
        if self.reserved != 0 { return Err(ARGUMENT); }
        let owner = context.get(self.owner)?;
        Ok((owner, parameter(owner, self.row, self.end)?))
    }
}

/// @brief 两端独立编号的根和节点数，按闭区间序号 O(1) 查阅，区间越界返回 RANGE。
/// # Safety
/// 创建线程独占本 DLL 的存活上下文。out 对齐，独占可写一条区间，与上下文及其存储
/// 分离。前件保持到同步返回。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_algebraic_projection_interval(
    ctx: *mut Opaque, owner: Handle, row: u64, out: *mut Interval,
) -> Status {
    // Safety：检查跨度、对象及行号后，按值写回完整区间。
    unsafe { call(ctx, |context| {
        check_spans(ctx, &[span(out, 1)?])?;
        context.outer(0, READ + size_of::<Interval>() as u64)?;
        let item = projected_interval(context.get(owner)?, row)?;
        let ends = [item.start, item.end];
        out.write(Interval {
            roots: ends.map(AlgebraicProjectedScalar::expression_roots),
            nodes: ends.map(AlgebraicProjectedScalar::expression_count),
            is_point: u32::from(item.is_point),
            reserved: 0,
        });
        Ok(())
    }) }
}

/// @brief O(1) 查询本端点的表达式节点。仅有理节点含随投影句柄失效的系数定位。
/// # Safety
/// 创建线程独占本 DLL 的存活上下文。out 对齐，独占可写一条节点记录，与上下文及其
/// 存储分离。前件保持到同步返回。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_algebraic_projection_node(
    ctx: *mut Opaque, endpoint: Endpoint, index: u32, out: *mut DistanceNode,
) -> Status {
    // Safety：先核验端号、真实目录和节点。只交付整数和定位符。
    unsafe { call(ctx, |context| {
        check_spans(ctx, &[span(out, 1)?])?;
        context.outer(0, READ + size_of::<DistanceNode>() as u64)?;
        let (_, value) = endpoint.get(context)?;
        let expr = value.expression(index).ok_or(RANGE)?;
        // 区间数为 u32，end 只可能为 0 或 1。对外部行号仍用受检换算。
        let row = endpoint.row.checked_mul(2).and_then(|n| n.checked_add(u64::from(endpoint.end))).ok_or(RANGE)?;
        let loc = Scalar { owner: endpoint.owner, row, table: ALGEBRAIC_COEFFICIENT, field: index };
        out.write(DistanceNode::from_expression(expr, loc));
        Ok(())
    }) }
}

// 两端可来自同一持有者。保留调用控制，把实际几何借入移交给同一受控账本。
fn compare(context: &Context, left: Endpoint, right: Option<Endpoint>, integer: i64) -> Result<i32> {
    context.outer(0, COMPARE)?;
    let (a, x) = left.get(context)?;
    let order = if let Some(right) = right {
        let (b, y) = right.get(context)?;
        let outer = context.outer(a.borrowed(Some(b))?, COMPARE)?;
        ops::compare(x, y, outer, context.cancel())
    } else {
        let outer = context.outer(a.borrowed(None)?, COMPARE)?;
        ops::compare_integer(x, integer, outer, context.cancel())
    }.map_err(kernel)?;
    context.check_cancel()?;
    Ok(order as i32)
}

/// @brief 精确比较两个端点参数，允许不同参数帧。按局部表达式、位长与消元计费。
/// # Safety
/// 创建线程独占本 DLL 的存活上下文。out 对齐，独占可写一个 i32，和上下文及其
/// 存储分离。前件保持到同步返回。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_algebraic_projection_compare(
    ctx: *mut Opaque, left: Endpoint, right: Endpoint, out: *mut i32,
) -> Status {
    // Safety：跨度检查、精确计算和最终取消检查成功后一次写回。
    unsafe { work(ctx, |context| {
        check_spans(ctx, &[span(out, 1)?])?;
        out.write(compare(context, left, Some(right), 0)?);
        Ok(())
    }) }
}

/// @brief 精确比较端点参数与 i64 整数。按局部表达式、位长与消元计费。
/// # Safety
/// 创建线程独占本 DLL 的存活上下文。out 对齐，独占可写一个 i32，和上下文及其
/// 存储分离。前件保持到同步返回。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_algebraic_projection_compare_integer(
    ctx: *mut Opaque, left: Endpoint, value: i64, out: *mut i32,
) -> Status {
    // Safety：跨度检查、精确计算和最终取消检查成功后一次写回。
    unsafe { work(ctx, |context| {
        check_spans(ctx, &[span(out, 1)?])?;
        out.write(compare(context, left, None, value)?);
        Ok(())
    }) }
}
