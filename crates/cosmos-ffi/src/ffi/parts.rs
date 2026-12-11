use super::{CONTROL, Opaque, call, work, disjoint, span};
use crate::{abi::Handle, context::Context, object::Object, parts::Parts, status::{HANDLE, Result, Status, kernel}};
use cosmos_api::bridge;
use std::mem::size_of;

fn output<T>(ctx: *mut Opaque, out: *mut T) -> Result<()> {
    disjoint(&span(ctx.cast::<Context>(), 1)?, &span(out, 1)?)
}

/// Safety：有效独占上下文及完整句柄输出。任一失败保留原输出。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_intersection_all(
    ctx: *mut Opaque, left: Handle, right: Handle, out: *mut Handle,
) -> Status {
    // Safety：输出经机械前件检查，两个源保持只读，直到分维对象发布才写入。
    unsafe {
        work(ctx, |context| {
            output(ctx, out)?;
            let a = context.get(left)?;
            let b = context.get(right)?;
            let outer = || {
                context.has_room()?;
                context.outer(a.borrowed(Some(b))?, CONTROL)
            };
            let parts = match (a, b) {
                (Object::Region(a), Object::Region(b)) => {
                    bridge::intersect_all(a, b, outer()?, context.cancel()).map(Parts::RegionIntersection)
                }
                (Object::Wire(a), Object::Wire(b)) => {
                    bridge::intersect_wires_all(a, b, outer()?, context.cancel()).map(Parts::WireIntersection)
                }
                (Object::Wire(a), Object::Region(b)) | (Object::Region(b), Object::Wire(a)) => {
                    bridge::intersect_wire_region_all(a, b, outer()?, context.cancel()).map(Parts::WireIntersection)
                }
                _ => return Err(HANDLE),
            }.map_err(kernel)?;
            out.write(context.publish_work(Object::Parts(parts), CONTROL)?);
            Ok(())
        })
    }
}

/// Safety：有效独占上下文及完整句柄输出。普通内缩以一个对象持有各维。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_inset_all(
    ctx: *mut Opaque, source: Handle, radius: u32, out: *mut Handle,
) -> Status {
    // Safety：分维几何完整发布之前不触碰 C 输出。
    unsafe {
        work(ctx, |context| {
            output(ctx, out)?;
            let object = context.get(source)?;
            let Object::Region(region) = object else { return Err(HANDLE); };
            context.has_room()?;
            let covered = if region.is_empty() { object.borrowed_inline() } else { object.borrowed(None)? };
            let outer = context.outer(covered, CONTROL)?;
            let inset = bridge::inset_all(region, radius, outer, context.cancel()).map_err(kernel)?;
            out.write(context.publish_work(Object::Parts(Parts::Inset(inset)), CONTROL)?);
            Ok(())
        })
    }
}

/// Safety：独占上下文及容纳三个句柄的可写输出。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_take_parts(
    ctx: *mut Opaque, report: Handle, out: *mut [Handle; 3],
) -> Status {
    // Safety：新句柄一次移交成功后，写完整输出。
    unsafe {
        call(ctx, |context| {
            output(ctx, out)?;
            let control = CONTROL + size_of::<([Object; 8], [crate::allocations::Registration; 6])>() as u64;
            let parts = context.take_parts(report, control)?;
            out.write(parts);
            Ok(())
        })
    }
}
