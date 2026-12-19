//! 由同一份自持报告生成连续行程。目录始终留在本次调用内，不跨槽保存借用。
use super::{
    ABSENT, Context, HANDLE, Handle, Object, Opaque, QUERY_CONTROL, RANGE, Result, Status,
    VISIT_CONTROL, VisitRange, bridge, check_spans, kernel, length::selection, position, size_of, span, work,
};
use super::super::reserve;
use crate::status::{INTERNAL, LIMIT};
use cosmos_api::{WireLength, WireLengthScope, WireRunMembership, WireSourceRun, WireVisitRuns};
use std::ops::Range;

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct Run {
    first: VisitRange,
    second: VisitRange,
    point_visit: u64,
    kind: u32,
    point_end: u32,
    start_included: u32,
    end_included: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct Membership { start: u64, span: u64, end: u64 }

// 覆盖临时目录的调用控制、接点解码和暂存本体。目录与数组的实际分配另计。
const CONTROL: u64 = QUERY_CONTROL + VISIT_CONTROL + size_of::<(
    [Result<WireVisitRuns<'static>>; 4], [Option<WireSourceRun<'static>>; 4],
    [Option<WireRunMembership>; 4], [WireLengthScope; 5], [Result<WireLength>; 4],
    [Result<Object>; 3], [Run; 5], [Membership; 5], [Range<usize>; 8],
    [usize; 35], [u64; 20], [Handle; 3], [Vec<Run>; 3],
)>() as u64;

fn directory(
    context: &Context, owner: Handle, contour: u64, mode: u32, component: u64, live: u64,
) -> Result<(WireVisitRuns<'_>, u64)> {
    let object = context.get(owner)?;
    let Object::WireVisits(report) = object else { return Err(HANDLE); };
    let scope = selection(mode, component)?;
    context.outer(0, live)?;
    let outer = context.outer(object.borrowed(None)?, live)?;
    let runs = bridge::wire_runs(report, position(contour)?, scope, outer, context.cancel()).map_err(kernel)?;
    Ok((runs, outer))
}

trait BatchItem: Copy {
    fn count(runs: &WireVisitRuns<'_>) -> usize;
    fn read(runs: &WireVisitRuns<'_>, offset: usize) -> Result<Self>;
}

fn range(rows: Range<usize>) -> VisitRange {
    VisitRange { first: rows.start as u64, count: rows.len() as u64 }
}

impl BatchItem for Run {
    fn count(runs: &WireVisitRuns<'_>) -> usize { runs.len() }

    fn read(runs: &WireVisitRuns<'_>, offset: usize) -> Result<Self> {
        let mut out = Run {
            first: range(0..0), second: range(0..0), point_visit: ABSENT,
            kind: 0, point_end: 0, start_included: 0, end_included: 0,
        };
        match runs.get(offset).ok_or(INTERNAL)? {
            WireSourceRun::Point { at } => {
                // 闭合缝也取出行起点，只有开放的最终接点没有出行。
                if let Some(row) = at.outgoing {
                    out.point_visit = row as u64;
                } else {
                    out.point_visit = at.incoming.ok_or(INTERNAL)? as u64;
                    out.point_end = 1;
                }
            }
            WireSourceRun::Span { first, second, start_included, end_included } => {
                out.kind = 1;
                out.first = range(first);
                if let Some(tail) = second { out.second = range(tail); }
                out.start_included = u32::from(start_included);
                out.end_included = u32::from(end_included);
            }
            WireSourceRun::Cycle { rows } => {
                out.kind = 2;
                out.first = range(rows);
            }
        }
        Ok(out)
    }
}

impl BatchItem for Membership {
    fn count(runs: &WireVisitRuns<'_>) -> usize { runs.rows().len() }

    fn read(runs: &WireVisitRuns<'_>, offset: usize) -> Result<Self> {
        let row = runs.rows().start.checked_add(offset).ok_or(LIMIT)?;
        let m = runs.membership(row).ok_or(INTERNAL)?;
        let id = |v: Option<usize>| v.map_or(ABSENT, |n| n as u64);
        Ok(Self { start: id(m.start), span: id(m.span), end: id(m.end) })
    }
}

/// @brief 同步生成整批按值记录，NULL 与容量零同时出现时仅取数量。
/// @post 失败不写任何输出。整批转换完成并最后观察取消后才写回。
/// @complexity 除建表外，对每项解码一次或对每行二分反查。暂存与实际输出等长。
/// # Safety
/// 创建线程独占本 DLL 存活上下文。count 指向对齐可写的一个 u64。非空数组的
/// 全部声明容量在单一活分配内对齐可写。两输出互斥，与内部存储和其他访问分离至返回。
unsafe fn batch<T: BatchItem>(
    ctx: *mut Opaque, owner: Handle, contour: u64, mode: u32, component: u64,
    out: *mut T, capacity: u64, count: *mut u64,
) -> Status {
    // Safety：先核声明跨度、对齐和分离。只复制完整暂存中已初始化的元素，空数组跳过。
    unsafe {
        work(ctx, |context| {
            let capacity = position(capacity)?;
            let buffer = span(out, capacity)?;
            let live = CONTROL.checked_add(buffer.len() as u64).and_then(|v| v.checked_add(8)).ok_or(LIMIT)?;
            check_spans(ctx, &[buffer, span(count, 1)?])?;
            let (runs, _) = directory(context, owner, contour, mode, component, live)?;
            let n = T::count(&runs);
            if out.is_null() {
                context.check_cancel()?;
                count.write(n as u64);
                return Ok(());
            }
            if n > capacity { return Err(RANGE); }
            let with_directory = live.checked_add(bridge::wire_runs_allocation_bytes(&runs)).ok_or(LIMIT)?;
            let mut staged = reserve::<T>(context, n, with_directory)?;
            for i in 0..n {
                context.check_cancel()?;
                staged.push(T::read(&runs, i)?);
            }
            context.check_cancel()?;
            if n != 0 { std::ptr::copy_nonoverlapping(staged.as_ptr(), out, n); }
            count.write(n as u64);
            Ok(())
        })
    }
}

/// 提取本轮廓的极大连续行程。按轮廓行数及来源二分构造，孤点另查接点。
/// # Safety
/// 创建线程独占存活上下文。计数和单一分配内的声明数组须对齐可写，相互及与内部存储、
/// 其他访问分离至返回。仅查数量可传空指针和零容量。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_wire_runs(
    ctx: *mut Opaque, owner: Handle, contour: u64, mode: u32, component: u64,
    out: *mut Run, capacity: u64, count: *mut u64,
) -> Status {
    // Safety：与 batch 的指针和独占前件相同。
    unsafe { batch(ctx, owner, contour, mode, component, out, capacity, count) }
}

/// 按本轮廓行序反查起点、开部与终点。每行三次二分，无逐行重建。
/// # Safety
/// 创建线程独占存活上下文。计数和单一分配内的声明数组须对齐可写，相互及与内部存储、
/// 其他访问分离至返回。仅查数量可传空指针和零容量。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_wire_run_memberships(
    ctx: *mut Opaque, owner: Handle, contour: u64, mode: u32, component: u64,
    out: *mut Membership, capacity: u64, count: *mut u64,
) -> Status {
    // Safety：与 batch 的指针和独占前件相同。
    unsafe { batch(ctx, owner, contour, mode, component, out, capacity, count) }
}

/// 按同一报告和条件重建已核目录，仅对指定项作一次整体量测。孤点精确零。
/// 成本含一次建表及该项各行解析积分和细化，失败保持输出。
/// # Safety
/// 创建线程独占本 DLL 存活上下文。一个句柄的输出对齐可写，与内部存储及其他访问分离至返回。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_measure_wire_run(
    ctx: *mut Opaque, owner: Handle, contour: u64, mode: u32, component: u64,
    index: u64, width_bits: u32, out: *mut Handle,
) -> Status {
    // Safety：先核输出、报告与目录。临时目录离开作用域后再发布长度和写回句柄。
    unsafe {
        work(ctx, |context| {
            check_spans(ctx, &[span(out, 1)?])?;
            let value = {
                let (runs, outer) = directory(context, owner, contour, mode, component, CONTROL)?;
                context.has_room()?;
                bridge::measure_wire_run(&runs, position(index)?, width_bits, outer, context.cancel()).map_err(kernel)?
            };
            out.write(context.publish_work(Object::WireLength(value), CONTROL)?);
            Ok(())
        })
    }
}
