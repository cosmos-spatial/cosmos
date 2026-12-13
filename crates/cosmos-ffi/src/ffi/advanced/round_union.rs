//! 一次提交异宽圆端支撑。C 行与实际几何的生命周期只在本次调用内重叠。
mod batches;
mod boundary_gaps;
mod boundary_report;

use super::{TABLE_CONTROL, check_spans, input_outer, reserve, span};
use crate::{
    abi::{ARC_CCW, ARC_CW, Handle, Point, SEGMENT},
    context::Context,
    ffi::{Opaque, query::point, with_input, work},
    object::Object,
    status::{ARGUMENT, LIMIT, Result, Status, kernel},
};
use cosmos_api::{ArcDirection, ClearanceSupport, DirectedFragment, RoundSupport, bridge};
use std::mem::size_of;

const POINT: u32 = 3;
const CIRCLE: u32 = 4;

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct Support {
    start: Point,
    end: Point,
    center: Point,
    kind: u32,
    diameter_nm: u32,
}

const CONTROL: u64 = TABLE_CONTROL + size_of::<(
    [Support; 4], [Result<RoundSupport>; 4], [ClearanceSupport; 4], [DirectedFragment; 4],
    [Vec<RoundSupport>; 3], [&[Support]; 4], [cosmos_api::Result<cosmos_api::AlgebraicRegion>; 3],
    [usize; 12], Handle,
)>() as u64;

fn live_bytes(count: usize) -> Result<u64> {
    let bytes = count.checked_mul(size_of::<Support>()).ok_or(LIMIT)?;
    CONTROL.checked_add(bytes as u64).ok_or(LIMIT)
}

// 同一行的类型、坐标和几何必须在读取下一行前验证，零径亦然。
// 只按本行的 kind 解释有效点。整圆没有人为接缝，不能编码为零长弧。
fn decode(row: Support) -> Result<RoundSupport> {
    let support = match row.kind {
        POINT => ClearanceSupport::Point(point(row.start)?),
        SEGMENT => ClearanceSupport::Fragment(DirectedFragment::Segment {
            start: row.start.into(), end: row.end.into(),
        }),
        ARC_CCW | ARC_CW => ClearanceSupport::Fragment(DirectedFragment::Arc {
            start: row.start.into(), end: row.end.into(), center: row.center.into(),
            direction: if row.kind == ARC_CCW { ArcDirection::Counterclockwise } else { ArcDirection::Clockwise },
        }),
        CIRCLE => ClearanceSupport::Circle { center: point(row.center)?, through: point(row.start)? },
        _ => return Err(ARGUMENT),
    };
    support.validate().map_err(kernel)?;
    Ok(RoundSupport { support, diameter_nm: row.diameter_nm })
}

// 检查外部数组和实际转换容量。此时只核对地址范围，不创建 C 输入借用。
fn admit(
    ctx: *mut Opaque, context: &Context, input: *const Support, count: usize, out: *mut Handle, extra: u64,
) -> Result<(Vec<RoundSupport>, u64)> {
    check_spans(ctx, &[span(input, count)?, span(out, 1)?])?;
    context.has_room()?;
    let live = live_bytes(count)?.checked_add(extra).ok_or(LIMIT)?;
    Ok((reserve(context, count, live)?, live))
}

// 转换表按整批一次准入。下层承担有效行及实际取消状态，余量与原始 C 行仍在上层。
fn build(
    context: &Context, input: &[Support], mut rows: Vec<RoundSupport>, live: u64, trace: bool,
) -> Result<Object> {
    for item in input {
        context.check_cancel()?;
        rows.push(decode(*item)?);
    }
    let outer = input_outer(context, live, &rows)?;
    if trace {
        bridge::trace_round_union(&rows, outer, context.cancel()).map(Object::RoundTrace).map_err(kernel)
    } else {
        bridge::round_union(&rows, outer, context.cancel()).map(Object::AlgebraicRegion).map_err(kernel)
    }
}

/// @brief 整片输入按各自的直径构造一次精确并集，输出自持代数区域。
/// @pre 同一 P0 坐标系，单位 nm。零径校验后不贡献面积，奇数直径保留半纳米。
/// @post 空批返回有效空区域。输入错误、预算、容量、取消或几何失败不改写输出。
/// @complexity 转换 O(n) 时间和空间，排列另计候选、真实事件、分量及位长，交点可达二次规模。
/// # Safety
/// 本 DLL 的存活上下文由创建线程串行独占。非空输入来自单一分配，完整初始化且只读，
/// 空批可传空指针。out 可独占写入一个句柄。输入输出均对齐、有效、互斥且与上下文
/// 及其内部存储分离，上述前件保持至同步返回。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_round_union(
    ctx: *mut Opaque, input: *const Support, count: u32, out: *mut Handle,
) -> Status {
    // Safety：限定上下文和数组借用的作用域。读取前检查范围、互斥和容量，注册后才写回。
    unsafe { work(ctx, |context| {
        let count = count as usize;
        let (rows, live) = admit(ctx, context, input, count, out, 0)?;
        let result = with_input(input, count, |input| build(context, input, rows, live, false))?;
        // 此处转换表已归还。原始 C 行、输出及控制保持计费至最后的取消裁决和注册。
        out.write(context.publish_work(result, live)?);
        Ok(())
    }) }
}

const TRACE_EXTRA: u64 = size_of::<[cosmos_api::Result<cosmos_api::RoundUnionTrace>; 3]>() as u64;

/// @brief 合成异宽材料并保留边界正长子片的全部来源。输入合同与 round_union 一致。
/// @post 同一次合成的区域、切点和原号共同签发。预算、取消或几何失败不产生报告。
/// @complexity 造面外另计实际外露经过的排序及来源输出量，读取不再借用输入。
/// # Safety
/// 本 DLL 的存活上下文由创建线程串行独占。非空输入在单一分配内且完整初始化、
/// 只读，空批允许空指针。输出独占可写一个句柄。各区间对齐、有效、互不交叠并
/// 与上下文及内部存储分离，调用方保持这些前件到同步返回。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_trace_round_union(
    ctx: *mut Opaque, input: *const Support, count: u32, out: *mut Handle,
) -> Status {
    // Safety：admit 核对完整范围及容量，借用至回调结束。注册及最终取消检查通过才写回。
    unsafe { work(ctx, |context| {
        let count = count as usize;
        let (rows, live) = admit(ctx, context, input, count, out, TRACE_EXTRA)?;
        let result = with_input(input, count, |input| build(context, input, rows, live, true))?;
        out.write(context.publish_work(result, live)?);
        Ok(())
    }) }
}

#[cfg(test)]
#[path = "round_trace_tests.rs"]
mod trace_tests;

#[cfg(test)]
#[path = "round_union_tests.rs"]
mod tests;
