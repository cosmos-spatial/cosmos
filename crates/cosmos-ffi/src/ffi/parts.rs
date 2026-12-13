use super::{CONTROL, Opaque, call, work, disjoint, span};
use crate::{abi::Handle, context::Context, object::Object, parts::Parts, status::{HANDLE, Result, Status, kernel}};
use cosmos_api::bridge;
use std::mem::size_of;

fn output<T>(ctx: *mut Opaque, out: *mut T) -> Result<()> {
    disjoint(&span(ctx.cast::<Context>(), 1)?, &span(out, 1)?)
}

// 新增线交路径在存活账中保留完整输出和分派描述符。
const CONTACT_CONTROL: u64 = CONTROL + size_of::<(
    Handle, [cosmos_api::RegionRef<'static>; 4], [Result<Parts>; 3],
)>() as u64;

fn contact_outer(context: &Context, a: &Object, b: &Object) -> Result<u64> {
    context.has_room()?;
    context.outer(0, CONTACT_CONTROL)?;
    context.outer(a.borrowed(Some(b))?, CONTACT_CONTROL)
}

/// 两个闭区域的交保留面、共边和孤点。含线时只交付共段及其外的共同孤点。
/// 桥接按常数个物理范围去重，排列和分维代价随候选、事件与数值位长增长。
/// # Safety
/// 创建线程独占本 DLL 的存活上下文。完整句柄输出对齐、可写，至返回均与上下文、
/// 内部存储及其余借用互斥。任一失败保留原输出。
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
            if let (Object::Wire(wire), Object::AlgebraicRegion(region))
                | (Object::AlgebraicRegion(region), Object::Wire(wire)) = (a, b)
            {
                let outer = contact_outer(context, a, b)?;
                let value = bridge::intersect_wire_algebraic_all(wire, region, outer, context.cancel()).map_err(kernel)?;
                let report = Object::Parts(Parts::AlgebraicWireIntersection(value));
                out.write(context.publish_work(report, CONTACT_CONTROL)?);
                return Ok(());
            }
            let algebraic = match (a, b) {
                (Object::AlgebraicRegion(x), Object::AlgebraicRegion(y)) => Some((x, y).into()),
                (Object::Region(x), Object::AlgebraicRegion(y)) => Some((x, y).into()),
                (Object::AlgebraicRegion(x), Object::Region(y)) => Some((x, y).into()),
                _ => None,
            };
            if let Some(input) = algebraic {
                // 完整驻留先准入。仅向内核移交它会按实际身份重计的输入和取消状态。
                const COST: u64 = CONTROL + size_of::<(
                    Handle, [cosmos_api::AlgebraicOperands<'_>; 3], [Result<Parts>; 3],
                )>() as u64;
                context.has_room()?;
                context.outer(0, COST)?;
                let outer = context.outer(a.borrowed(Some(b))?, COST)?;
                let value = bridge::intersect_algebraic_all(input, outer, context.cancel()).map_err(kernel)?;
                let report = Object::Parts(Parts::AlgebraicIntersection(value));
                out.write(context.publish_work(report, COST)?);
                return Ok(());
            }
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

/// 取两个区域真边界的交，或一份线集与区域真边界的交。保留解析共段和孤点。
/// 按常数个存储范围计量，排列成本随实际候选、事件、精确位长和输出增长。
/// # Safety
/// 创建线程独占本 DLL 的有效上下文。out 至同步返回对齐、可写一个句柄，
/// 与上下文、内部存储及其他访问互斥。任何失败保留原输出。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_intersect_boundaries(
    ctx: *mut Opaque, left: Handle, right: Handle, out: *mut Handle,
) -> Status {
    // Safety：按契约独占上下文并核对输出跨度。发布成功前只读两份输入。
    unsafe {
        work(ctx, |context| {
            output(ctx, out)?;
            let a = context.get(left)?;
            let b = context.get(right)?;
            let value = match (a, b) {
                (Object::Wire(wire), other) | (other, Object::Wire(wire)) => {
                    let region = other.region_ref()?;
                    let outer = contact_outer(context, a, b)?;
                    bridge::intersect_wire_boundary(wire, region, outer, context.cancel())
                }
                _ => {
                    let (left, right) = (a.region_ref()?, b.region_ref()?);
                    let outer = contact_outer(context, a, b)?;
                    bridge::intersect_boundaries(left, right, outer, context.cancel())
                }
            }.map_err(kernel)?;
            let report = Object::Parts(Parts::AlgebraicWireIntersection(value));
            out.write(context.publish_work(report, CONTACT_CONTROL)?);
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
