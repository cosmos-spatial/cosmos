//! 同一上下文内两个闭投影的净距判限和最近段交付。
use super::QUERY_CONTROL;
use crate::{
    abi::Handle, context::Context, ffi::{Opaque, advanced::output, work}, object::Object,
    status::{HANDLE, Result, Status, kernel},
};
use cosmos_api::bridge;
use std::mem::size_of;

#[repr(C)]
pub(crate) struct Comparison {
    has_pair: u32,
    order: i32,
}

const COMPARE: u64 = QUERY_CONTROL + size_of::<Comparison>() as u64;
const SPAN: u64 = QUERY_CONTROL + size_of::<Handle>() as u64;

// 先核验上层在途工作集，再移交下层确实会重计的借用。两参数可引用同一对象。
fn inputs(
    context: &Context, left: Handle, right: Handle, control: u64,
) -> Result<(&Object, &Object, u64)> {
    context.outer(0, control)?;
    let a = context.get(left)?;
    let b = context.get(right)?;
    if !matches!((a, b), (Object::Projection(_), Object::Projection(_))
        | (Object::AlgebraicProjection(_), Object::AlgebraicProjection(_))) {
        return Err(HANDLE);
    }
    let outer = context.outer(a.borrowed(Some(b))?, control)?;
    Ok((a, b, outer))
}

fn compare(context: &Context, left: Handle, right: Handle, limit_nm: u64) -> Result<Comparison> {
    let (a, b, outer) = inputs(context, left, right, COMPARE)?;
    let order = match (a, b) {
        (Object::Projection(x), Object::Projection(y)) => {
            bridge::compare_projection_gap(x, y, limit_nm, outer, context.cancel())
        }
        (Object::AlgebraicProjection(x), Object::AlgebraicProjection(y)) => {
            bridge::algebraic_projection::compare_gap(x, y, limit_nm, outer, context.cancel())
        }
        _ => return Err(HANDLE),
    }.map_err(kernel)?;
    let result = match order {
        Some(value) => Comparison { has_pair: 1, order: value as i32 },
        None => Comparison { has_pair: 0, order: 0 },
    };
    context.check_cancel()?;
    Ok(result)
}

fn closest(context: &mut Context, left: Handle, right: Handle) -> Result<Handle> {
    let (a, b, outer) = inputs(context, left, right, SPAN)?;
    context.has_room()?;
    let value = match (a, b) {
        (Object::Projection(x), Object::Projection(y)) => {
            bridge::closest_projection_span(x, y, outer, context.cancel()).map(Object::Projection)
        }
        (Object::AlgebraicProjection(x), Object::AlgebraicProjection(y)) => {
            bridge::algebraic_projection::closest_span(x, y, outer, context.cancel()).map(Object::AlgebraicProjection)
        }
        _ => return Err(HANDLE),
    }.map_err(kernel)?;
    context.publish_work(value, SPAN)
}

/// @brief 比较同帧投影的最小欧氏间距和整纳米限值，空输入无最近对。
/// @complexity 两侧合计 n 个闭区间共 O(n+1) 次精确运算，另计位长。无需新句柄。
/// # Safety
/// 本 DLL 的存活上下文由创建线程串行独占。out 对齐、独占、可写一个比较结果，
/// 与上下文及其持有的存储分离。上述前件保持到同步返回。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_projection_compare_gap(
    ctx: *mut Opaque, left: Handle, right: Handle, limit_nm: u64, out: *mut Comparison,
) -> Status {
    // Safety：work 限定独占借用。校验输出范围后，仅在比较和最后取消裁决成功后一次写回。
    unsafe { work(ctx, |context| {
        output(ctx, out)?;
        out.write(compare(context, left, right, limit_nm)?);
        Ok(())
    }) }
}

/// @brief 返回一条自持的同帧最短段，任一为空则返回有效空投影。失败不消费输入。
/// @complexity 两侧合计 n 个闭区间共 O(n+1) 次精确运算，另计位长及结果写出。
/// # Safety
/// 本 DLL 的存活上下文由创建线程串行独占。out 对齐、独占、可写一个句柄，
/// 与上下文及其持有的存储分离。上述前件保持到同步返回。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_projection_closest_span(
    ctx: *mut Opaque, left: Handle, right: Handle, out: *mut Handle,
) -> Status {
    // Safety：先校验互斥输出，仅在 publish_work 完成取消裁决和句柄注册后一次写回。
    unsafe { work(ctx, |context| {
        output(ctx, out)?;
        out.write(closest(context, left, right)?);
        Ok(())
    }) }
}

#[cfg(test)]
#[path = "projection_pair_tests.rs"]
mod projection_tests;
