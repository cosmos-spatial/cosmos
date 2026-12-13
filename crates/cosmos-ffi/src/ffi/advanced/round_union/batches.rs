//! 两个只读批次共用一次转换及排列。地址计费与左右材料的逻辑归属分别处理。
mod request;

use request::Request;
use super::{
    CONTROL, Context, Handle, LIMIT, Object, Opaque, Result, RoundSupport, Status, Support,
    bridge, check_spans, decode, input_outer, kernel, reserve, span, with_input, work,
};
use crate::{ffi::advanced::union_bytes, parts::Parts};
use cosmos_api::RegionBooleanOperation as Operation;
use std::{mem::size_of, ops::Range};

type Raw = (*const Support, u32);

// CONTROL 含一个完整输出句柄、单行解码、转换所有者和区域返回槽。
// 双批另计两侧描述符、分割借用、操作码和分维返回。原始请求占用下列固定字槽。
const COST: u64 = CONTROL + size_of::<(
    [[Raw; 2]; 4], [Range<usize>; 8], [[&[Support]; 2]; 4], [[&[RoundSupport]; 2]; 4],
    [Request<Operation>; 6], [cosmos_api::Result<cosmos_api::AlgebraicOrdinaryIntersection>; 4],
    [Result<Object>; 3], [usize; 12],
)>() as u64;

const TRACE_EXTRA: u64 = size_of::<[cosmos_api::Result<cosmos_api::RoundBooleanTrace>; 4]>() as u64;

const CONTACT_EXTRA: u64 = size_of::<[cosmos_api::Result<cosmos_api::RoundIntersectionTrace>; 4]>() as u64;

fn evaluate(
    context: &Context, input: [&[Support]; 2], mut rows: Vec<RoundSupport>, live: u64, op: Request<Operation>,
) -> Result<Object> {
    // 同一个原始地址可以在两侧各出现一次。即便某侧为空也校验另一侧全部记录。
    for side in input {
        for &item in side {
            context.check_cancel()?;
            rows.push(decode(item)?);
        }
    }
    let outer = input_outer(context, live, &rows)?;
    let (left, right) = rows.split_at(input[0].len());
    let cancel = context.cancel();
    match op {
        Request::Regular(op) => bridge::round_boolean([left, right], op, outer, cancel)
            .map(Object::AlgebraicRegion),
        Request::Trace(op) => bridge::trace_round_boolean([left, right], op, outer, cancel)
            .map(Object::RoundBooleanTrace),
        Request::Contacts => bridge::trace_round_intersection([left, right], outer, cancel)
            .map(Object::RoundIntersectionTrace),
        Request::Ordinary => bridge::round_intersection_all([left, right], outer, cancel)
            .map(|value| Object::Parts(Parts::AlgebraicIntersection(value))),
    }.map_err(kernel)
}

/// 只在两批完整准入后借用原始记录。非法正则操作码直接报错。
/// # Safety
/// 遵守四个入口的独占上下文和输出约定。两组完整记录可重叠，只读且有效至返回。
unsafe fn submit(ctx: *mut Opaque, op: Request<u32>, input: [Raw; 2], out: *mut Handle) -> Status {
    // Safety：work 只借活上下文。两个数组分别检查范围及与输出和上下文的互斥。
    // 业务记录仅在回调中共享读取，转换表返回后已销毁，发布成功才写独占输出。
    unsafe { work(ctx, |context| {
        let op = op.decode()?;
        let [(left, n), (right, m)] = input.map(|(p, count)| (p, count as usize));
        let a = span(left, n)?;
        let b = span(right, m)?;
        let target = span(out, 1)?;
        check_spans(ctx, &[a.clone(), target.clone()])?;
        check_spans(ctx, &[b.clone(), target])?;
        context.has_room()?;
        let fixed = match op {
            Request::Trace(_) => COST + TRACE_EXTRA,
            Request::Contacts => COST + CONTACT_EXTRA,
            _ => COST,
        };
        let live = fixed.checked_add(union_bytes([a, b])).ok_or(LIMIT)?;
        let rows = reserve(context, n.checked_add(m).ok_or(LIMIT)?, live)?;
        let object = with_input(left, n, |x| with_input(right, m, |y| {
            evaluate(context, [x, y], rows, live, op)
        }))?;
        out.write(context.publish_work(object, live)?);
        Ok(())
    }) }
}

/// 两侧各取异宽材料并集，再求二维正则并、交、左差或异或。结果自持。
/// 支撑与直径沿用 round_union，奇数直径保留半纳米。失败或取消不写回。
/// 转换耗时及空间 O(n+m)，共同排列另计候选、真实事件、分量与精确值位长。
/// # Safety
/// 本 DLL 的活上下文由创建线程串行独占。各非空输入数组来自单一分配，
/// 对齐、已初始化且只读，两数组可重叠，空批允许空指针。out 可独占写入一个
/// 对齐句柄并与输入分离。输入输出均与上下文及其内部存储分离，保持有效至返回。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_round_boolean(
    ctx: *mut Opaque, op: u32, left: *const Support, n: u32, right: *const Support, m: u32, out: *mut Handle,
) -> Status {
    // Safety：原样传递两组只读输入、独占上下文和输出，借用限本次调用。
    unsafe { submit(ctx, Request::Regular(op), [(left, n), (right, m)], out) }
}

/// 两批材料的普通闭集交。支撑与直径同 round_boolean，包含面外余曲和孤点。
/// 同一次排列后另按实际原子、顶点、经过和输出位长计费。失败不交付部分结果。
/// # Safety
/// 创建线程串行独占本 DLL 的活上下文。每个非空数组来自单一分配，对齐、完整
/// 初始化且只读，空批允许空指针。两输入可重叠。out 独占可写一个对齐句柄且与
/// 输入分离。输入输出均与上下文及内部存储分离，所有前件保持至同步返回。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_round_intersection_all(
    ctx: *mut Opaque, left: *const Support, n: u32, right: *const Support, m: u32, out: *mut Handle,
) -> Status {
    // Safety：与正则入口相同的借用前件，使用完整分维交的固定选择。
    unsafe { submit(ctx, Request::Ordinary, [(left, n), (right, m)], out) }
}

/// 同 round_boolean 合成两批闭材料，并对每个有向成品子片保留两列来源。
/// 只在该批真实覆盖发生跳变时记录。失败或取消不发布部分区域或来源。
/// 共同排列外，按实际经过数 S 另计 O(S log(S+1)) 排序与输出，结果自持。
/// # Safety
/// 创建线程独占本 DLL 的活上下文。每侧非空数组均来自单一分配，对齐、完整
/// 初始化且只读，空批允许空指针。两输入可重叠。out 独占可写一个对齐句柄，
/// 与输入互斥。各区间与上下文和内部存储分离，上述前件保持至同步返回。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_trace_round_boolean(
    ctx: *mut Opaque, op: u32, left: *const Support, n: u32, right: *const Support, m: u32, out: *mut Handle,
) -> Status {
    // Safety：同正则入口的借用约定，提交时额外计入有向报告转换与交付。
    unsafe { submit(ctx, Request::Trace(op), [(left, n), (right, m)], out) }
}

/// 两批异宽材料求完整普通交，保留每条余曲和孤点的左右原号。零径项仍校验。
/// 几何与原号共同签发。除普通交外另按相关经过及排序计费，不展开原号配对。
/// # Safety
/// 本 DLL 的活上下文由创建线程串行独占。每侧非空数组来自单一分配，对齐、
/// 已完整初始化且只读，可共享原始记录，空批允许空指针。out 可独占写入一个
/// 对齐句柄且与输入互斥。各区间与上下文及内部存储分离，有效至同步返回。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_trace_round_intersection(
    ctx: *mut Opaque, left: *const Support, n: u32, right: *const Support, m: u32, out: *mut Handle,
) -> Status {
    // Safety：与普通交相同的独占与借用前件。只在报告完整发布后写回。
    unsafe { submit(ctx, Request::Contacts, [(left, n), (right, m)], out) }
}

#[cfg(test)]
mod contact_tests;

#[cfg(test)]
mod trace_tests;

#[cfg(test)]
#[path = "batches_tests.rs"]
mod tests;
