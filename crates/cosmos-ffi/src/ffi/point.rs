use super::{CONTROL, Opaque, call, work, disjoint, span, with_input};
use crate::{
    abi::{Handle, MAX_POINT_READ, MAX_POINTS, Point},
    context::Context,
    object::Object,
    status::{HANDLE, LIMIT, RANGE, Status, kernel},
};
use cosmos_api::{RawPoint32, RawPoint64, bridge::{self, PointBatch}};
use std::mem::size_of;

/// Safety：C 头约定的独占上下文和可写输出。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_point(ctx: *mut Opaque, point: Point, out: *mut Handle) -> Status {
    // Safety：只在结果发布后写入一个对齐句柄。
    unsafe {
        work(ctx, |context| {
            let out_span = span(out, 1)?;
            disjoint(&out_span, &span(ctx.cast::<Context>(), 1)?)?;
            context.has_room()?;
            let value = cosmos_api::Point::try_from_i32(RawPoint32::new(point.x, point.y)).map_err(kernel)?;
            out.write(context.publish_work(Object::Point(value), CONTROL)?);
            Ok(())
        })
    }
}

macro_rules! point_set_entry {
    ($name:ident, $record:ty, $batch:ident) => {
        /// Safety：C 头约定的独占上下文、可写输出和已初始化只读坐标。
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            ctx: *mut Opaque, points: *const $record, count: u32, out: *mut Handle,
        ) -> Status {
            // Safety：对应 RawPoint 的 repr(C) 只含固定宽度整数。先校验地址和数量。
            unsafe {
                work(ctx, |context| {
                    let count = count as usize;
                    if count > MAX_POINTS { return Err(LIMIT); }
                    let input_span = span(points, count)?;
                    let out_span = span(out, 1)?;
                    let context_span = span(ctx.cast::<Context>(), 1)?;
                    disjoint(&input_span, &out_span)?;
                    disjoint(&input_span, &context_span)?;
                    disjoint(&out_span, &context_span)?;
                    context.has_room()?;
                    let outer = context.outer(0, CONTROL)?;
                    let result = with_input(points, count, |values| {
                        bridge::point_set(PointBatch::$batch(values), outer, context.cancel_state()).map_err(kernel)
                    })?;
                    out.write(context.publish_work(Object::PointSet(result), CONTROL)?);
                    Ok(())
                })
            }
        }
    };
}

point_set_entry!(cosmos_v1_point_set, RawPoint32, I32);
point_set_entry!(cosmos_v1_point_set64, RawPoint64, I64);

/// Safety：C 头约定的独占上下文和长度为 count 的可写点记录数组。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_points(
    ctx: *mut Opaque, points: Handle, first: u64, count: u32, out: *mut Point,
) -> Status {
    // Safety：索引区间和地址已先核验，规范点集迭代在固定可读区间内按值访问。
    unsafe {
        call(ctx, |context| {
            if count as usize > MAX_POINT_READ { return Err(LIMIT); }
            let out_span = span(out, count as usize)?;
            disjoint(&out_span, &span(ctx.cast::<Context>(), 1)?)?;
            let Object::PointSet(points) = context.get(points)? else { return Err(HANDLE); };
            if first.checked_add(u64::from(count)).is_none_or(|last| last > points.len()) {
                return Err(RANGE);
            }
            context.outer(0, CONTROL + (count as usize * size_of::<Point>()) as u64)?;
            for (index, point) in points.iter().skip(first as usize).take(count as usize).enumerate() {
                out.add(index).write(Point { x: point.x(), y: point.y() });
            }
            Ok(())
        })
    }
}
