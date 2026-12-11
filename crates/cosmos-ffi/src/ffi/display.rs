use super::{CONTROL, Opaque, call, disjoint, span};
use crate::{
    abi::{Handle, MAX_GRID_BATCH}, context::Context, display, object::Object,
    status::{ALLOCATION, HANDLE, LIMIT, RANGE, Result, Status, kernel},
};
use cosmos_api::bridge;
use std::mem::size_of;

/// Safety：有效独占上下文与 count 条可写显示曲线记录。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_display_edges(
    ctx: *mut Opaque, source: Handle, first: u64, count: u32, out: *mut display::Edge,
) -> Status {
    // Safety：完整暂存后才复制，任何索引或显示失败均保留原 C 输出。
    unsafe {
        call(ctx, |context| {
            let count = count as usize;
            if count > MAX_GRID_BATCH { return Err(LIMIT); }
            disjoint(&span(ctx.cast::<Context>(), 1)?, &span(out, count)?)?;
            let source = context.get(source)?.grid_source()?;
            let edges = bridge::exact_counts(source).map_err(kernel)?[1];
            let start = first as usize;
            let end = start.checked_add(count).filter(|&end| end <= edges).ok_or(RANGE)?;
            let control = CONTROL + size_of::<([bridge::ExactEdge<'_>; 8], [display::Edge; 4], [f64; 64])>() as u64;
            let requested = (count * size_of::<display::Edge>()) as u64;
            let (mut rows, outer) = stage(context, count, control + requested)?;
            for index in start..end {
                let exact = bridge::exact_edge(source, index).map_err(kernel)?;
                rows.push(display::edge(&exact, outer)?);
            }
            if count != 0 {
                rows.as_ptr().copy_to_nonoverlapping(out, count);
            }
            Ok(())
        })
    }
}

/// Safety：有效独占上下文与一份对齐可写显示点对。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_display_pair(
    ctx: *mut Opaque, source: Handle, out: *mut display::Pair,
) -> Status {
    // Safety：同一已发布表达式表一次取值，整条记录成功后写入。
    unsafe {
        call(ctx, |context| {
            disjoint(&span(ctx.cast::<Context>(), 1)?, &span(out, 1)?)?;
            let Object::Distance(value) = context.get(source)? else { return Err(HANDLE); };
            let (mut terms, _) = stage(context, value.expression_count() as usize, CONTROL)?;
            out.write(display::pair(value, &mut terms)?);
            Ok(())
        })
    }
}

fn stage<T>(context: &Context, count: usize, control: u64) -> Result<(Vec<T>, u64)> {
    let size = |n: usize| n.checked_mul(size_of::<T>()).map(|v| v as u64).ok_or(LIMIT);
    context.outer(0, control.checked_add(size(count)?).ok_or(LIMIT)?)?;
    let mut items = Vec::new();
    items.try_reserve_exact(count).map_err(|_| ALLOCATION)?;
    let outer = context.outer(0, control.checked_add(size(items.capacity())?).ok_or(LIMIT)?)?;
    Ok((items, outer))
}
