//! 自持的限距原片报告。片号、两侧分量、支撑端点与整项分类属于同次构造。
use super::{
    CONTROL, Context, Handle, LIMIT, Object, Opaque, Result, RoundSupport, Status, Support,
    admit, bridge, check_spans, decode, kernel, span, with_input, work,
};
use super::boundary_gaps::{gap_code, placement_code};
use crate::{
    ffi::{call, query::capacity_bytes},
    status::{HANDLE, INTERNAL, RANGE},
};
use cosmos_api::{RoundBoundaryReport, RoundSupportBoundaryClearance};
use std::mem::{size_of, size_of_val};

#[cfg(test)]
mod tests;

#[repr(C)]
pub(crate) struct Summary {
    count: u64, limit_nm: u32, reserved: u32,
}

#[repr(C)]
pub(crate) struct Row {
    hit_count: u64, placement: u32, reserved: u32,
}

#[repr(C)]
pub(crate) struct Hit {
    piece: u64, interior: u64, closed: u64, complement: u64,
    gap_kind: u32, lower_nm: u32, enters_interior: u32, reserved: u32,
}

const EXTRA: u64 = size_of::<(
    [Result<Object>; 3], [Result<RoundBoundaryReport>; 4], [RoundSupportBoundaryClearance; 4],
    [Summary; 3], [Row; 3], [Hit; 3], [Handle; 4], [usize; 28], [u32; 8],
)>() as u64;

/// C 转换表有效部分移交原生，余量始终留在本层。冻结报告不保存输入切片。
fn build(
    context: &Context, object: &Object, items: &[Support], mut rows: Vec<RoundSupport>, live: u64, limit_nm: u32,
) -> Result<RoundBoundaryReport> {
    for &item in items {
        context.check_cancel()?;
        rows.push(decode(item)?);
    }
    let tail = capacity_bytes(&rows).checked_sub(size_of_val(rows.as_slice()) as u64).ok_or(INTERNAL)?;
    let outer = context.outer(object.borrowed(None)?, live.checked_add(tail).ok_or(LIMIT)?)?;
    bridge::trace_round_boundary(object.region_ref()?, &rows, limit_nm, outer, context.cancel()).map_err(kernel)
}

/// @brief 按支撑原序列出限距内的全部目标规范片，保留每片最小间距、进入标志和两侧归属。
/// @pre 支撑格式同 round_union，目标是同坐标系的普通或代数区域。整纳米限值含等号。
/// @post 空批保留目标目录，零径仍核支撑和参考点。成功后可释放原目标，失败不写回。
/// @complexity 一次单侧连通与批量限距，另计候选、精确位长、二分与命中排序，稠密时可二次。
/// # Safety
/// 创建线程独占本 DLL 存活上下文。非空输入来自单一分配的对齐只读完整初始化数组，
/// 含 count 项。输出独占可写一个对齐句柄。各段彼此及与上下文和内部存储分离至返回。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_trace_round_boundary(
    ctx: *mut Opaque, region: Handle, input: *const Support, count: u32, limit_nm: u32, out: *mut Handle,
) -> Status {
    // Safety：先核身份，admit 检查输入输出跨度和整批容量，只在回调内借用。
    // 原始表及转换余量全程计费，成功登记且通过最终取消裁决后写一个句柄。
    unsafe {
        work(ctx, |context| {
            let object = context.get(region)?;
            object.region_ref()?;
            let n = count as usize;
            let (rows, live) = admit(ctx, context, input, n, out, EXTRA)?;
            let report = with_input(input, n, |items| build(context, object, items, rows, live, limit_nm))?;
            out.write(context.publish_work(Object::RoundBoundary(report), live)?);
            Ok(())
        })
    }
}

fn read(context: &Context, owner: Handle, bytes: usize) -> Result<&RoundBoundaryReport> {
    let Object::RoundBoundary(report) = context.get(owner)? else { return Err(HANDLE); };
    context.outer(0, (CONTROL + EXTRA).checked_add(bytes as u64).ok_or(LIMIT)?)?;
    Ok(report)
}

/// Safety：创建线程独占有效上下文及与其分离、对齐可写的单个报告汇总。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_round_boundary_summary(
    ctx: *mut Opaque, owner: Handle, out: *mut Summary,
) -> Status {
    // Safety：先核对输出跨度和报告身份，汇总全部就绪后单次写回。
    unsafe {
        call(ctx, |context| {
            check_spans(ctx, &[span(out, 1)?])?;
            let report = read(context, owner, size_of::<Summary>())?;
            out.write(Summary { count: report.len() as u64, limit_nm: report.limit_nm(), reserved: 0 });
            Ok(())
        })
    }
}

/// Safety：同报告汇总，输出为一个对齐、独占可写的整项行。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_round_boundary_row(
    ctx: *mut Opaque, owner: Handle, item: u64, out: *mut Row,
) -> Status {
    // Safety：确定有效行号、行长和分类后一次写出，失败不触碰输出。
    unsafe {
        call(ctx, |context| {
            check_spans(ctx, &[span(out, 1)?])?;
            let report = read(context, owner, size_of::<Row>())?;
            let i = usize::try_from(item).map_err(|_| RANGE)?;
            let hit_count = report.hit_count(i).ok_or(RANGE)? as u64;
            let placement = placement_code(report.placement(i).ok_or(INTERNAL)?);
            out.write(Row { hit_count, placement, reserved: 0 });
            Ok(())
        })
    }
}

/// Safety：同报告汇总，输出为一个对齐、独占可写的原片记录。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_round_boundary_hit(
    ctx: *mut Opaque, owner: Handle, item: u64, position: u64, out: *mut Hit,
) -> Status {
    // Safety：跨度、类型和两个位置均在写回前核对。只输出局部编号，不导出内部引用。
    unsafe {
        call(ctx, |context| {
            check_spans(ctx, &[span(out, 1)?])?;
            let report = read(context, owner, size_of::<Hit>())?;
            let i = usize::try_from(item).map_err(|_| RANGE)?;
            let k = usize::try_from(position).map_err(|_| RANGE)?;
            if k >= report.hit_count(i).ok_or(RANGE)? { return Err(RANGE); }
            let value = report.hit(i,k).ok_or(INTERNAL)?;
            let (gap_kind, lower_nm) = gap_code(value.gap);
            out.write(Hit {
                piece: value.piece as u64, interior: value.components.interior as u64,
                closed: value.components.closed as u64, complement: value.components.complement as u64,
                gap_kind, lower_nm, enters_interior: u32::from(value.enters_interior), reserved: 0,
            });
            Ok(())
        })
    }
}
