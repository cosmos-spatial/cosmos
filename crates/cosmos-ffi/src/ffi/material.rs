use super::{CONTROL, Opaque, work, disjoint, span, with_input};
use crate::{
    abi::{Contour, ExactContour, Fragment, Handle, MAX_FRAGMENTS},
    context::Context,
    object::Object,
    region,
    status::{ARGUMENT, HANDLE, LIMIT, Result, Status, kernel},
};
use cosmos_api::{FillRule, bridge};

/// Safety：C 头约定的独占上下文、两个只读数组及互斥句柄输出。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_wire(
    ctx: *mut Opaque, fragments: *const Fragment, fragment_count: u32,
    contours: *const ExactContour, contour_count: u32, out: *mut Handle,
) -> Status {
    // Safety：轮廓与片段借用仅在 span 校验后的本次回调有效。
    unsafe {
        work(ctx, |context| {
            let result = contours_input(ctx, context, fragments, fragment_count,
                contours, contour_count, out, |fragments, contours| {
                    region::wire(context, fragments, contours, CONTROL).map(Object::Wire)
                })?;
            out.write(context.publish_work(result, CONTROL)?);
            Ok(())
        })
    }
}

/// Safety：C 头约定的独占上下文、两个只读数组及互斥句柄输出。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_fill(
    ctx: *mut Opaque, fragments: *const Fragment, fragment_count: u32,
    contours: *const Contour, contour_count: u32, rule: u32, out: *mut Handle,
) -> Status {
    // Safety：应用与整纳米造面一致的借用和唯一输出合同。
    unsafe {
        work(ctx, |context| {
            let rule = match rule {
                0 => FillRule::EvenOdd,
                1 => FillRule::NonZero,
                _ => return Err(ARGUMENT),
            };
            let result = contours_input(ctx, context, fragments, fragment_count,
                contours, contour_count, out, |fragments, contours| {
                    region::build(context, fragments, contours, Some(rule), CONTROL).map(Object::Region)
                })?;
            out.write(context.publish_work(result, CONTROL)?);
            Ok(())
        })
    }
}

/// Safety：C 输入数组在调用期间只读，输出和上下文分别独占，检查物理值域后才借用。
unsafe fn contours_input<C>(
    ctx: *mut Opaque, context: &Context, fragments: *const Fragment, fragment_count: u32,
    contours: *const C, contour_count: u32, out: *mut Handle,
    build: impl FnOnce(&[Fragment], &[C]) -> Result<Object>,
) -> Result<Object> {
    let (fragment_count, contour_count) = (fragment_count as usize, contour_count as usize);
    if fragment_count > MAX_FRAGMENTS || contour_count > MAX_FRAGMENTS { return Err(LIMIT); }
    let spans = [
        span(ctx.cast::<Context>(), 1)?, span(fragments, fragment_count)?,
        span(contours, contour_count)?, span(out, 1)?,
    ];
    for (index, range) in spans.iter().enumerate() {
        for before in &spans[..index] { disjoint(range, before)?; }
    }
    context.has_room()?;
    // Safety：C 保证实际可读写性，所有已检查输入区间均不重叠。
    unsafe {
        with_input(fragments, fragment_count, |fragments| {
            with_input(contours, contour_count, |contours| build(fragments, contours))
        })
    }
}

macro_rules! buffer_entry {
    ($name:ident, $factor:literal) => {
        /// Safety：C 头约定的有效独占上下文及可写句柄输出。
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            ctx: *mut Opaque, source: Handle, size_nm: u32, out: *mut Handle,
        ) -> Status {
            // Safety：校验输出且完成发布后才写值。
            unsafe {
                work(ctx, |context| {
                    check_out(ctx, out)?;
                    let input = context.get(source)?;
                    let twice_radius = $factor * u64::from(size_nm);
                    let outer = |empty| operation_outer(context, input, empty || twice_radius == 0);
                    let value = match input {
                        Object::Wire(wire) => bridge::buffer_wire(wire, twice_radius, outer(wire.is_empty())?, context.cancel())
                            .map(Object::AlgebraicRegion),
                        Object::PointSet(points) => bridge::buffer_points(points, twice_radius, outer(points.is_empty())?, context.cancel())
                            .map(Object::Region),
                        _ => return Err(HANDLE),
                    }.map_err(kernel)?;
                    out.write(context.publish_work(value, CONTROL)?);
                    Ok(())
                })
            }
        }
    };
}

buffer_entry!(cosmos_v1_buffer, 2);
buffer_entry!(cosmos_v1_buffer_diameter, 1);

macro_rules! offset_entry {
    ($name:ident, $operation:ident) => {
        /// Safety：C 头约定的有效独占上下文及可写句柄输出。
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            ctx: *mut Opaque, source: Handle, radius_nm: u32, out: *mut Handle,
        ) -> Status {
            // Safety：输出仅在有效输入和几何发布后写入。
            unsafe {
                work(ctx, |context| {
                    check_out(ctx, out)?;
                    let input = context.get(source)?;
                    let Object::Region(region) = input else { return Err(HANDLE); };
                    let outer = operation_outer(context, input, region.is_empty())?;
                    let result = bridge::$operation(region, radius_nm, outer, context.cancel()).map_err(kernel)?;
                    out.write(context.publish_work(Object::AlgebraicRegion(result), CONTROL)?);
                    Ok(())
                })
            }
        }
    };
}

offset_entry!(cosmos_v1_offset, offset);
offset_entry!(cosmos_v1_inset, inset);

/// Safety：C 头约定的独占上下文和互斥句柄输出。无法无损转换时写零。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_as_region(ctx: *mut Opaque, source: Handle, out: *mut Handle) -> Status {
    // Safety：已确认输出布局及与上下文的互斥。失败不会触及原输出。
    unsafe {
        work(ctx, |context| {
            check_out(ctx, out)?;
            let input = context.get(source)?;
            let Object::AlgebraicRegion(region) = input else { return Err(HANDLE); };
            let outer = context.outer(input.borrowed(None)?, CONTROL)?;
            let value = bridge::as_region(region, outer, context.cancel()).map_err(kernel)?;
            let handle = match value {
                Some(value) => context.publish_work(Object::Region(value), CONTROL)?,
                None => { context.check_cancel()?; 0 },
            };
            out.write(handle);
            Ok(())
        })
    }
}

fn check_out(ctx: *mut Opaque, out: *mut Handle) -> Result<()> {
    disjoint(&span(ctx.cast::<Context>(), 1)?, &span(out, 1)?)
}

fn operation_outer(context: &Context, input: &Object, inline_only: bool) -> Result<u64> {
    context.has_room()?;
    let covered = if inline_only { input.borrowed_inline() } else { input.borrowed(None)? };
    context.outer(covered, CONTROL)
}
