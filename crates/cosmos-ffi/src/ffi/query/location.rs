use super::{QUERY_CONTROL, component_locations, capacity_bytes, check_spans, point, points, reserve};
use crate::{
    abi::{Contour, Handle, MAX_FRAGMENTS, MAX_POINTS, Point},
    ffi::{Opaque, work, span, with_input},
    object::Object,
    region::partition,
    status::{ARGUMENT, HANDLE, LIMIT, Status, kernel},
};
use cosmos_api::{FillRule, bridge};
use std::mem::size_of_val;

/// Safety：C 头约定的独占上下文及一个对齐可写位置。普通和代数区域使用相同三态。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_locate(ctx: *mut Opaque, owner: Handle, p: Point, out: *mut u8) -> Status {
    // Safety：先确认输出和句柄，原生求值完成后写一个状态。
    unsafe {
        work(ctx, |context| {
            check_spans(ctx, &[span(out, 1)?])?;
            let p = point(p)?;
            let object = context.get(owner)?;
            let outer = context.outer(object.borrowed(None)?, QUERY_CONTROL + 1)?;
            let result = match object {
                Object::Region(region) => bridge::locate(region, p, outer, context.cancel()),
                Object::AlgebraicRegion(region) => {
                    // 紧凑代数分支不建账。其完整驻留和调用本体仍须在 Bridge 预检。
                    context.outer(0, QUERY_CONTROL + 1)?;
                    bridge::locate_algebraic(region, p, outer, context.cancel())
                }
                _ => return Err(HANDLE),
            }.map_err(kernel)?;
            context.check_cancel()?;
            out.write(result as u8);
            Ok(())
        })
    }
}

/// Safety：有效独占上下文、count 个整纳米点和 count 个互斥可写结果。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_locate_batch(
    ctx: *mut Opaque, owner: Handle, input: *const Point, count: u32, out: *mut u8,
) -> Status {
    // Safety：只借用经过范围核验的输入，冻结结果全部签发后才按原有次序写回。
    unsafe {
        work(ctx, |context| {
            let count = count as usize;
            if count > MAX_POINTS { return Err(LIMIT); }
            let raw = span(input, count)?;
            let buffers = (raw.len() + count) as u64;
            check_spans(ctx, &[raw, span(out, count)?])?;
            let object = context.get(owner)?;
            if let Object::AlgebraicRegion(_) = object {
                let live = component_locations::CONTROL + buffers;
                context.outer(0, live)?;
                if count == 0 { return context.check_cancel(); }
                let staged = with_input(input, count, |q| component_locations::classify(context, object, q, live))?;
                context.check_cancel()?;
                // 整批转换完成，非空输出与临时表分离。此后不再有可失败的逐点计算。
                staged.as_ptr().copy_to_nonoverlapping(out, count);
                return Ok(());
            }
            let Object::Region(region) = object else { return Err(HANDLE); };
            let live = QUERY_CONTROL + buffers;
            context.outer(0, live)?;
            let result = with_input(input, count, |input| {
                let points = points(context, input, live)?;
                let tail = capacity_bytes(&points) - size_of_val(points.as_slice()) as u64;
                let outer = context.outer(object.borrowed(None)?, live + tail)?;
                bridge::locate_batch(region, &points, outer, context.cancel()).map_err(kernel)
            })?;
            context.check_cancel()?;
            for (i, location) in result.iter().enumerate() { out.add(i).write(location as u8); }
            Ok(())
        })
    }
}

/// Safety：闭合整数轮廓的平坦原点、切片目录、查询及对应的输出数组互不重叠。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_locate_contours(
    ctx: *mut Opaque, vertices: *const Point, vertex_count: u32, contours: *const Contour,
    contour_count: u32, rule: u32, input: *const Point, count: u32, out: *mut u8,
) -> Status {
    // Safety：在构造借用及输出前校验全部跨度；失败保持整个输出。
    unsafe {
        work(ctx, |context| {
            let (vertex_count, contour_count, count) = (vertex_count as usize, contour_count as usize, count as usize);
            if vertex_count > MAX_POINTS || contour_count > MAX_FRAGMENTS || count > MAX_POINTS { return Err(LIMIT); }
            let rule = match rule {
                0 => FillRule::EvenOdd,
                1 => FillRule::NonZero,
                _ => return Err(ARGUMENT),
            };
            check_spans(ctx, &[span(vertices, vertex_count)?, span(contours, contour_count)?,
                span(input, count)?, span(out, count)?])?;
            let result = with_input(vertices, vertex_count, |vertices| {
                with_input(contours, contour_count, |contours| {
                    with_input(input, count, |input| {
                        let live = QUERY_CONTROL + (size_of_val(vertices) + size_of_val(contours)
                            + size_of_val(input) + count) as u64;
                        context.outer(0, live)?;
                        partition(context, vertices.len(), contours.iter().map(|c| (c.first, c.count)))?;
                        let geometry = points(context, vertices, live)?;
                        let geometry_bytes = capacity_bytes(&geometry);
                        let queries = points(context, input, live + geometry_bytes)?;
                        let converted = geometry_bytes + capacity_bytes(&queries);
                        let mut slices = reserve(context, contours.len(), live + converted)?;
                        for contour in contours {
                            context.check_cancel()?;
                            let first = contour.first as usize;
                            slices.push(&geometry[first..first + contour.count as usize]);
                        }
                        let used = size_of_val(geometry.as_slice()) + size_of_val(queries.as_slice()) + size_of_val(slices.as_slice());
                        let tail = converted + capacity_bytes(&slices) - used as u64;
                        bridge::locate_contours(&slices, rule, &queries, context.outer(0, live + tail)?, context.cancel())
                            .map_err(kernel)
                    })
                })
            })?;
            context.check_cancel()?;
            for (i, location) in result.iter().enumerate() { out.add(i).write(location as u8); }
            Ok(())
        })
    }
}
