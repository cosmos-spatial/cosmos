//! 把同次已核的分量和点位移入一个结果槽。报告没有几何或外部数组借用。
use super::{QUERY_CONTROL, capacity_bytes, check_spans, points, reserve};
use crate::{
    abi::{Handle, MAX_GRID_BATCH, MAX_POINTS, Point},
    context::Context,
    ffi::{Opaque, call, span, with_input, work},
    object::Object,
    status::{HANDLE, INTERNAL, LIMIT, RANGE, Result, Status, kernel},
    views::ABSENT,
};
use cosmos_api::{
    RegionComponentLocation as Hit, RegionLocationReport, RegionPointLocation as Side, bridge,
};
use std::mem::{size_of, size_of_val};

#[cfg(test)]
mod tests;

#[repr(C)]
pub(crate) struct Summary {
    points: u64, pieces: u64, interiors: u64, closed: u64, holes: u64,
}

#[repr(C)]
pub(crate) struct Piece {
    interior: u64, closed: u64, complement: u64,
}

#[repr(C)]
pub(crate) struct Location {
    location: u8, reserved: [u8; 7], interior: u64, closed: u64, complement: u64, piece_count: u64,
}

pub(super) const CONTROL: u64 = QUERY_CONTROL + size_of::<(
    [RegionLocationReport; 4], [Result<Object>; 3], [Hit<'static>; 5], [Vec<cosmos_api::Point>; 3],
    [Vec<u8>; 3], [Summary; 3], [Piece; 3], [Location; 3], [Handle; 4], [usize; 24],
)>() as u64;

/// 只把原材料和转换后点的有效部分交给原生计量。原点数组、余量、输出和暂存仍在外账。
fn build(context: &Context, object: &Object, input: &[Point], live: u64) -> Result<RegionLocationReport> {
    let material = object.region_ref()?;
    let converted = points(context, input, live)?;
    let tail = capacity_bytes(&converted).checked_sub(size_of_val(converted.as_slice()) as u64).ok_or(INTERNAL)?;
    let outer = context.outer(object.borrowed(None)?, live.checked_add(tail).ok_or(LIMIT)?)?;
    bridge::locate_components(material, &converted, outer, context.cancel()).map_err(kernel)
}

pub(super) fn location(hit: Hit<'_>) -> Location {
    let mut row = Location {
        location: category(&hit) as u8, reserved: [0; 7], interior: ABSENT,
        closed: ABSENT, complement: ABSENT, piece_count: 0,
    };
    match hit {
        Hit::Interior { interior, closed } => {
            row.interior = interior as u64;
            row.closed = closed as u64;
        }
        Hit::Boundary { closed, pieces } => {
            row.closed = closed as u64;
            row.piece_count = pieces.len() as u64;
        }
        Hit::Complement { complement } => row.complement = complement as u64,
    }
    row
}

fn category(hit: &Hit<'_>) -> Side {
    match hit {
        Hit::Interior { .. } => Side::Interior,
        Hit::Complement { .. } => Side::Exterior,
        Hit::Boundary { .. } => Side::Boundary,
    }
}

/// 三态输出先留足全部暂存，再执行同一次批量查询。转换时两张已核表同时在场，
/// 不再申请内存。取消或内部解码失败均丢弃整批，调用方在写回前作最终取消检查。
pub(super) fn classify(context: &Context, object: &Object, input: &[Point], live: u64) -> Result<Vec<u8>> {
    let mut staged = reserve::<u8>(context, input.len(), live)?;
    let live = live.checked_add(capacity_bytes(&staged)).ok_or(LIMIT)?;
    let report = build(context, object, input, live)?;
    for i in 0..input.len() {
        context.check_cancel()?;
        staged.push(category(&report.get(i).ok_or(INTERNAL)?) as u8);
    }
    Ok(staged)
}

/// @brief 同次核验区域连通与整批点定位，移交两张冻结表，不复制几何或点数组。
/// @post 空点表保留分量目录，空区域全部在外部。超限、取消、失败均无部分结果。
/// @complexity 一次区域排列及批量定位，另计实际候选、命中及位长。移交为常数时间。
/// Safety：创建线程独占存活上下文。连续已初始化点数组和单个可写句柄对齐且与彼此、
/// 上下文及其内部存储分离，前件持续至返回。空数组可为空指针。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_locate_components(
    ctx: *mut Opaque, owner: Handle, input: *const Point, count: u32, out: *mut Handle,
) -> Status {
    // Safety：在借用输入前核验非空段、身份与预算。整份报告入槽后才写出句柄。
    unsafe {
        work(ctx, |context| {
            let count = count as usize;
            if count > MAX_POINTS { return Err(LIMIT); }
            let raw = span(input, count)?;
            let live = CONTROL + raw.len() as u64 + size_of::<Handle>() as u64;
            check_spans(ctx, &[raw, span(out, 1)?])?;
            let object = context.get(owner)?;
            object.region_ref()?;
            context.has_room()?;
            context.outer(0, live)?;
            let report = with_input(input, count, |p| build(context, object, p, live))?;
            out.write(context.publish_work(Object::Locations(report), live)?);
            Ok(())
        })
    }
}

fn read(context: &Context, owner: Handle, bytes: usize) -> Result<&bridge::LocationTable> {
    let report = match context.get(owner)? {
        Object::Locations(r) => bridge::point_locations(r),
        Object::RoundBoundary(r) => bridge::round_endpoints(r),
        _ => return Err(HANDLE),
    };
    context.outer(0, CONTROL.checked_add(bytes as u64).ok_or(LIMIT)?)?;
    Ok(report)
}

fn position(i: u64) -> Result<usize> { usize::try_from(i).map_err(|_| RANGE) }

/// Safety：本线程独占有效上下文及与之分离、完整可写的单个汇总记录。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_location_summary(ctx: *mut Opaque, owner: Handle, out: *mut Summary) -> Status {
    // Safety：先核跨度和报告身份，全部字段就绪后一次写出。
    unsafe {
        call(ctx, |context| {
            check_spans(ctx, &[span(out, 1)?])?;
            let r = read(context, owner, size_of::<Summary>())?;
            out.write(Summary {
                points: r.len() as u64, pieces: r.piece_count() as u64, interiors: r.interior_count() as u64,
                closed: r.closed_count() as u64, holes: r.hole_count() as u64,
            });
            Ok(())
        })
    }
}

/// Safety：同汇总读取前件，输出为一个对齐、独占的片归属记录。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_location_piece(
    ctx: *mut Opaque, owner: Handle, piece: u64, out: *mut Piece,
) -> Status {
    // Safety：核验有效输出跨度和原片号后一次写出三列。
    unsafe {
        call(ctx, |context| {
            check_spans(ctx, &[span(out, 1)?])?;
            let p = match context.get(owner)? {
                Object::WireVisits(r) => {
                    context.outer(0, CONTROL + size_of::<Piece>() as u64)?;
                    r.piece(position(piece)?)
                }
                _ => read(context, owner, size_of::<Piece>())?.piece(position(piece)?),
            }.ok_or(RANGE)?;
            out.write(Piece { interior: p.interior as u64, closed: p.closed as u64, complement: p.complement as u64 });
            Ok(())
        })
    }
}

/// Safety：同汇总读取前件，输出为一个对齐、独占的点位记录。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_component_location(
    ctx: *mut Opaque, owner: Handle, point: u64, out: *mut Location,
) -> Status {
    // Safety：确认原序点号，整条记录含保留位在局部填好后再写回。
    unsafe {
        call(ctx, |context| {
            check_spans(ctx, &[span(out, 1)?])?;
            let r = read(context, owner, size_of::<Location>())?;
            let hit = r.get(position(point)?).ok_or(RANGE)?;
            out.write(location(hit));
            Ok(())
        })
    }
}

/// Safety：创建线程独占有效上下文。非空输出为单一分配内对齐、独占可写的 count
/// 个片号，保持与上下文和内部存储分离至返回。零项仍校验点号和起点，允许空指针。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_location_hits(
    ctx: *mut Opaque, owner: Handle, point: u64, first: u64, count: u32, out: *mut u32,
) -> Status {
    // Safety：只复制已核范围内的冻结片号，长度为零时不对输出做指针运算。
    unsafe {
        call(ctx, |context| {
            let count = count as usize;
            if count > MAX_GRID_BATCH { return Err(LIMIT); }
            let dest = span(out, count)?;
            let bytes = dest.len();
            check_spans(ctx, &[dest])?;
            let r = read(context, owner, bytes)?;
            let ids = match r.get(position(point)?).ok_or(RANGE)? {
                Hit::Boundary { pieces, .. } => pieces,
                _ => &[],
            };
            let start = position(first)?;
            let end = start.checked_add(count).ok_or(RANGE)?;
            let part = ids.get(start..end).ok_or(RANGE)?;
            if count != 0 { part.as_ptr().copy_to_nonoverlapping(out, count); }
            Ok(())
        })
    }
}
