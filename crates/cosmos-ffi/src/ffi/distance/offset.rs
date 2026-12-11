use super::{DISTANCE_CONTROL, Geometry, Operand};
use crate::{
    abi::Handle,
    ffi::{Opaque, advanced::output, call, work},
    object::Object,
    status::{ARGUMENT, HANDLE, Status, kernel},
    views::{OffsetPair, offset_pair},
};
use cosmos_api::{OffsetDistanceOperands, bridge};

#[repr(C)]
pub(crate) struct Radius {
    present: u32,
    radius_nm: u32,
}

/// Safety：有效独占上下文和一条可写输出，均与活跃对象分离。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_offset_radius(ctx: *mut Opaque, region: Handle, out: *mut Radius) -> Status {
    // Safety：借出直接外扩记录中的构造资格，只在成功后写回。
    unsafe { call(ctx, |context| {
        output(ctx, out)?;
        context.outer(0, DISTANCE_CONTROL + size_of::<Radius>() as u64)?;
        let Object::AlgebraicRegion(region) = context.get(region)? else { return Err(HANDLE); };
        let radius = region.disk_offset_measurement_radius_nm();
        out.write(Radius { present: u32::from(radius.is_some()), radius_nm: radius.unwrap_or(0) });
        Ok(())
    }) }
}

/// Safety：有效独占上下文和互斥可写结果句柄。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_offset_distance(
    ctx: *mut Opaque, a: Operand, b: Operand, out: *mut Handle,
) -> Status {
    // Safety：按原专业资格与两侧次序量测，统一在完整结果发布后写回。
    unsafe { work(ctx, |context| {
        output(ctx, out)?;
        let resident = context.outer(0, DISTANCE_CONTROL)?;
        let (left, left_empty) = a.borrow(context)?;
        let (right, right_empty) = b.borrow(context)?;
        let inputs = match (left, right) {
            (Geometry::Region(a), Geometry::Ordinary(b)) => OffsetDistanceOperands::OffsetLeft(a, b),
            (Geometry::Ordinary(a), Geometry::Region(b)) => OffsetDistanceOperands::OffsetRight(a, b),
            (Geometry::Region(a), Geometry::Region(b)) => OffsetDistanceOperands::Both(a, b),
            _ => return Err(ARGUMENT),
        };
        // 资格错误先于空集短路。非空路径继续由内核核验普通点的共同域。
        let qualified = |geometry| match geometry {
            Geometry::Region(region) => region.disk_offset_measurement_radius_nm().is_some(),
            _ => true,
        };
        if !qualified(left) || !qualified(right) { return Err(ARGUMENT); }
        let value = if left_empty || right_empty {
            None
        } else {
            context.has_room()?;
            bridge::offset_distance(inputs, resident, context.cancel()).map_err(kernel)?
        };
        let handle = match value {
            Some(value) => context.publish_work(Object::OffsetDistance(value), DISTANCE_CONTROL)?,
            None => { context.check_cancel()?; 0 },
        };
        out.write(handle);
        Ok(())
    }) }
}

/// Safety：有效独占上下文和互斥可写报告。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_offset_pair(ctx: *mut Opaque, owner: Handle, out: *mut OffsetPair) -> Status {
    // Safety：定位符严格绑定于本次已发布结果；读操作允许在取消后继续。
    unsafe { call(ctx, |context| {
        output(ctx, out)?;
        context.outer(0, DISTANCE_CONTROL + 4 * size_of::<OffsetPair>() as u64)?;
        let Object::OffsetDistance(value) = context.get(owner)? else { return Err(HANDLE); };
        out.write(offset_pair(owner, value));
        Ok(())
    }) }
}
