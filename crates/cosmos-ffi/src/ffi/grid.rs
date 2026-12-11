use super::{CONTROL, Opaque, call, work, disjoint, query::check_spans, span};
use crate::{
    abi::{GridEdge, GridPoint, GridSize, GridSpec, Handle, MAX_GRID_BATCH},
    context::Context,
    grid,
    object::Object,
    status::{ALLOCATION, ARGUMENT, HANDLE, LIMIT, RANGE, Result, Status, kernel},
};
use cosmos_api::{Grid, GridExport, bridge};
use std::mem::size_of;

/// @brief 在冻结格号索引中批读同格点出现号，保留索引次序与重复。
/// @complexity N 为导出点数，K 为请求长度，O(log N + K) 时间、O(1) 额外空间。
/// Safety：独占上下文、count 个可写出现号及一份可写总数，均互斥。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_grid_points_at(
    ctx: *mut Opaque, owner: Handle, x: i64, y: i64, first: u64, count: u32, out: *mut u64, total: *mut u64,
) -> Status {
    // Safety：全部地址、容量和分页范围通过预检后，仅复制冻结编号。
    unsafe { call(ctx, |context| {
        if count as usize > MAX_GRID_BATCH { return Err(LIMIT); }
        check_spans(ctx, &[span(out, count as usize)?, span(total, 1)?])?;
        context.outer(0, CONTROL + (u64::from(count) + 1) * size_of::<u64>() as u64)?;
        let Object::Grid(grid) = context.get(owner)? else { return Err(HANDLE); };
        let positions = grid.points_at([x, y]);
        let len = positions.len() as u64;
        first.checked_add(u64::from(count)).filter(|&end| end <= len).ok_or(RANGE)?;
        for (index, value) in positions.skip(first as usize).take(count as usize).enumerate() {
            out.add(index).write(value as u64);
        }
        total.write(len);
        Ok(())
    }) }
}

/// Safety：C 头约定的有效独占上下文及可写输出。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_export_grid(
    ctx: *mut Opaque,
    region: Handle,
    spec: GridSpec,
    out: *mut Handle,
) -> Status {
    // Safety：仅在输出地址预验且网格投影完整发布后写入句柄。
    unsafe {
        work(ctx, |context| {
            span(out, 1)?;
            if spec.reserved != 0 {
                return Err(ARGUMENT);
            }
            let grid =
                Grid::new([spec.origin_x_nm, spec.origin_y_nm], spec.pitch_nm).map_err(kernel)?;
            let object = context.get(region)?;
            let source = object.grid_source()?;
            context.has_room()?;
            let outer = context.outer(object.borrowed(None)?, CONTROL)?;
            let result = bridge::export_grid(grid, source, outer, context.cancel()).map_err(kernel)?;
            out.write(context.publish_work(Object::Grid(result), CONTROL)?);
            Ok(())
        })
    }
}

/// Safety：C 头约定的有效独占上下文及可写输出。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_grid_size(
    ctx: *mut Opaque,
    grid: Handle,
    out: *mut GridSize,
) -> Status {
    // Safety：只有当前上下文的网格句柄可以读取，输出按 C 前件可写。
    unsafe {
        call(ctx, |context| {
            check_spans(ctx, &[span(out, 1)?])?;
            context.outer(0, CONTROL + size_of::<GridSize>() as u64)?;
            let Object::Grid(grid) = context.get(grid)? else {
                return Err(HANDLE);
            };
            out.write(GridSize {
                points: grid.point_count() as u64,
                edges: grid.edge_count() as u64,
            });
            Ok(())
        })
    }
}

/// Safety：C 头约定的有效独占上下文及容纳 count 个点的可写输出。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_grid_points(
    ctx: *mut Opaque,
    handle: Handle,
    first: u64,
    count: u32,
    out: *mut GridPoint,
) -> Status {
    // Safety：先在账内组织完整批次，再复制到满足调用前件的 C 存储。
    unsafe {
        call(ctx, |context| {
            let staged = batch(
                context,
                handle,
                first,
                count,
                out,
                GridExport::point_count,
                grid::point,
            )?;
            if !staged.is_empty() {
                staged.as_ptr().copy_to_nonoverlapping(out, staged.len());
            }
            Ok(())
        })
    }
}

/// Safety：C 头约定的有效独占上下文及容纳 count 个边的可写输出。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_grid_edges(
    ctx: *mut Opaque,
    handle: Handle,
    first: u64,
    count: u32,
    out: *mut GridEdge,
) -> Status {
    // Safety：先在账内组织完整批次，再复制到满足调用前件的 C 存储。
    unsafe {
        call(ctx, |context| {
            let staged = batch(
                context,
                handle,
                first,
                count,
                out,
                GridExport::edge_count,
                grid::edge,
            )?;
            if !staged.is_empty() {
                staged.as_ptr().copy_to_nonoverlapping(out, staged.len());
            }
            Ok(())
        })
    }
}

fn batch<T>(
    context: &Context,
    handle: Handle,
    first: u64,
    count: u32,
    out: *mut T,
    available: impl FnOnce(&GridExport) -> usize,
    record: impl Fn(&GridExport, usize) -> Result<T>,
) -> Result<Vec<T>> {
    let count = count as usize;
    if count > MAX_GRID_BATCH {
        return Err(LIMIT);
    }
    let Object::Grid(grid) = context.get(handle)? else {
        return Err(HANDLE);
    };
    let start = first as usize;
    let end = start
        .checked_add(count)
        .filter(|&end| end <= available(grid))
        .ok_or(RANGE)?;
    span(out, count)?;
    let requested = (count * size_of::<T>()) as u64;
    context.outer(0, CONTROL + requested * 2)?;
    let mut staged = Vec::new();
    staged.try_reserve_exact(count).map_err(|_| ALLOCATION)?;
    let actual = (staged.capacity() * size_of::<T>()) as u64;
    context.outer(0, CONTROL + requested + actual)?;
    for index in start..end {
        staged.push(record(grid, index)?);
    }
    Ok(staged)
}

/// Safety：独占上下文及可写的网格表概要。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_grid_info(
    ctx: *mut Opaque, handle: Handle, out: *mut grid::tables::Info,
) -> Status {
    // Safety：先验证地址和归属，再一次写记录。
    unsafe {
        call(ctx, |context| {
            disjoint(&span(ctx.cast::<Context>(), 1)?, &span(out, 1)?)?;
            let Object::Grid(value) = context.get(handle)? else { return Err(HANDLE); };
            context.outer(0, CONTROL)?;
            out.write(grid::tables::info(value));
            Ok(())
        })
    }
}

/// Safety：独占上下文及容纳 count 条记录的可写数组。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_grid_rows(
    ctx: *mut Opaque, handle: Handle, table: u32, first: u64, count: u32, out: *mut grid::tables::Row,
) -> Status {
    // Safety：类型、索引和不交叠范围经检查，先受控暂存完整批次。
    unsafe {
        call(ctx, |context| {
            let table = table as usize;
            if table >= 8 { return Err(ARGUMENT); }
            if count as usize > MAX_GRID_BATCH { return Err(LIMIT); }
            disjoint(&span(ctx.cast::<Context>(), 1)?, &span(out, count as usize)?)?;
            let values = batch(
                context, handle, first, count, out,
                |grid| grid::tables::counts(grid)[table],
                |grid, index| grid::tables::read(grid, table, index),
            )?;
            if !values.is_empty() {
                values.as_ptr().copy_to_nonoverlapping(out, values.len());
            }
            Ok(())
        })
    }
}
