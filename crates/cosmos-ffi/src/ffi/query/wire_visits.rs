//! 一份原序经过报告的构造、目录和有向记录。只在本次同步调用中借用报告。
use super::{QUERY_CONTROL, check_spans, component_locations::{Location, location}};
use crate::{
    abi::Handle, context::Context, ffi::{Opaque, call, span, work}, object::Object,
    status::{HANDLE, RANGE, Result, Status, kernel},
    views::{ABSENT, Scalar, wire_visits::{VISIT_CONTROL, fields}},
};
use cosmos_api::{RegionComponentLocation as Hit, SourceDirection, WireVisitReport, bridge};
use std::mem::size_of;

mod junction;
mod length;
mod runs;
#[cfg(test)]
mod tests;

#[repr(C)]
pub(crate) struct Summary {
    sources: u64, visits: u64, wire_edges: u64, rows: u64,
    pieces: u64, interiors: u64, closed: u64, holes: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct VisitRange { first: u64, count: u64 }

#[repr(C)]
pub(crate) struct Visit {
    coordinates: [Scalar; 4],
    carrier: [Scalar; 3],
    middle: Location,
    endpoints: [Location; 2],
    source: u64,
    row: u64,
    wire_edge: u64,
    subinterval: u64,
    piece: u64,
    kind: u32,
    reversed: u32,
    material_on_left: u32,
    reserved: u32,
}

const BUILD: u64 = QUERY_CONTROL + size_of::<(
    [Result<WireVisitReport>; 4], [Result<Object>; 3], [cosmos_api::RegionRef<'static>; 3], Handle,
)>() as u64;

const READ: u64 = QUERY_CONTROL + VISIT_CONTROL + size_of::<(
    [Visit; 3], [Summary; 2], [VisitRange; 2], [Location; 6], [Scalar; 14], [usize; 24],
)>() as u64;

/// 交付同次来源与材料表。计量完整驻留，再把两输入和取消状态交给各原生阶段。
/// 成本按材料和线面排列、实际声明排序、命中与精确位长计算，不复制重走。
/// # Safety
/// 创建线程独占存活上下文，输出对齐且可写一个句柄，与上下文、内部对象和其他访问分离至返回。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_trace_wire_visits(
    ctx: *mut Opaque, wire: Handle, region: Handle, out: *mut Handle,
) -> Status {
    // Safety：核对输出跨度及对象身份，报告整份入槽后再提交句柄。
    unsafe {
        work(ctx, |context| {
            check_spans(ctx, &[span(out, 1)?])?;
            let a = context.get(wire)?;
            let b = context.get(region)?;
            let Object::Wire(line) = a else { return Err(HANDLE); };
            let target = b.region_ref()?;
            context.has_room()?;
            context.outer(0, BUILD)?;
            let outer = context.outer(a.borrowed(Some(b))?, BUILD)?;
            let report = bridge::trace_wire_visits(line, target, outer, context.cancel()).map_err(kernel)?;
            out.write(context.publish_work(Object::WireVisits(report), BUILD)?);
            Ok(())
        })
    }
}

fn read<T>(ctx: *mut Opaque, context: &Context, owner: Handle, out: *mut T) -> Result<&WireVisitReport> {
    read_with_extra(ctx, context, owner, out, 0)
}

fn read_with_extra<T>(
    ctx: *mut Opaque, context: &Context, owner: Handle, out: *mut T, extra: u64,
) -> Result<&WireVisitReport> {
    check_spans(ctx, &[span(out, 1)?])?;
    let Object::WireVisits(report) = context.get(owner)? else { return Err(HANDLE); };
    context.outer(0, READ + size_of::<T>() as u64 + extra)?;
    Ok(report)
}

fn position(n: u64) -> Result<usize> { usize::try_from(n).map_err(|_| RANGE) }

/// Safety：创建线程独占上下文。输出一个对齐、独占且与上下文和内部对象分离的汇总。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_wire_visit_summary(
    ctx: *mut Opaque, owner: Handle, out: *mut Summary,
) -> Status {
    // Safety：同一有效报告的常数个计数，一次写出。
    unsafe {
        call(ctx, |context| {
            let r = read(ctx, context, owner, out)?;
            out.write(Summary {
                sources: r.source_count() as u64, visits: r.len() as u64,
                wire_edges: r.wire_edge_count() as u64, rows: r.row_count() as u64,
                pieces: r.piece_count() as u64, interiors: r.interior_count() as u64,
                closed: r.closed_count() as u64, holes: r.hole_count() as u64,
            });
            Ok(())
        })
    }
}

/// Safety：创建线程独占上下文，完整可写的范围记录对齐且与其他借用分离。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_wire_visit_range(
    ctx: *mut Opaque, owner: Handle, source: u64, out: *mut VisitRange,
) -> Status {
    // Safety：先核对来源号，再提交该来源的首行和行数。
    unsafe {
        call(ctx, |context| {
            let r = read(ctx, context, owner, out)?;
            let rows = r.source_range(position(source)?).ok_or(RANGE)?;
            out.write(VisitRange { first: rows.start as u64, count: rows.len() as u64 });
            Ok(())
        })
    }
}

/// 按完整经过号二分查找声明块。开部、端点与方向来自同一行，标量定位符随报告失效。
/// # Safety
/// 创建线程独占上下文，输出一个对齐可写的经过记录，与上下文和内部存储等其他借用互斥。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_wire_visit(
    ctx: *mut Opaque, owner: Handle, i: u64, out: *mut Visit,
) -> Status {
    // Safety：所有解码都在写出前完成。只传出编号和按值定位符。
    unsafe {
        call(ctx, |context| {
            let r = read(ctx, context, owner, out)?;
            let v = r.get(position(i)?).ok_or(RANGE)?;
            let (coordinates, carrier, kind) = fields(owner, i, v.curve)?;
            out.write(Visit {
                coordinates, carrier, kind,
                middle: location(v.location), endpoints: v.endpoints.map(location),
                source: v.source as u64, row: v.row as u64,
                wire_edge: v.wire_edge as u64, subinterval: v.subinterval as u64,
                piece: v.boundary.map_or(ABSENT, |b| b.piece as u64),
                reversed: u32::from(v.direction == SourceDirection::Reverse),
                material_on_left: u32::from(v.boundary.is_some_and(|b| b.material_on_left)),
                reserved: 0,
            });
            Ok(())
        })
    }
}

/// Safety：创建线程独占上下文，单个片号的输出持续对齐可写，与其他访问互斥。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_wire_visit_hit(
    ctx: *mut Opaque, owner: Handle, i: u64, end: u32, hit: u64, out: *mut u64,
) -> Status {
    // Safety：核验有向端号和端内序号后一次写回。
    unsafe {
        call(ctx, |context| {
            let r = read(ctx, context, owner, out)?;
            let v = r.get(position(i)?).ok_or(RANGE)?;
            let Some(Hit::Boundary { pieces, .. }) = v.endpoints.get(end as usize) else { return Err(RANGE); };
            let piece = *pieces.get(position(hit)?).ok_or(RANGE)?;
            out.write(u64::from(piece));
            Ok(())
        })
    }
}
