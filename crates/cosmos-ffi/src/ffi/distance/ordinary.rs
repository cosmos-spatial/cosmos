use super::{DISTANCE_CONTROL, Geometry, Operand};
use crate::{
    abi::Handle,
    ffi::{Opaque, advanced::output, call, work},
    object::Object,
    status::{ARGUMENT, HANDLE, Status, kernel},
    views::{ORDINARY_METRIC, Scalar},
};
use cosmos_api::bridge;

/// Safety：有效独占上下文和互斥可写结果句柄。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_distance_ordinary(
    ctx: *mut Opaque, a: Operand, b: Operand, out: *mut Handle,
) -> Status {
    // Safety：受检普通源保留原精确根式，完整结果发布后才交付独立句柄。
    unsafe { work(ctx, |context| {
        output(ctx, out)?;
        context.outer(0, DISTANCE_CONTROL)?;
        let (left, left_empty) = a.borrow(context)?;
        let (right, right_empty) = b.borrow(context)?;
        let (Geometry::Ordinary(left), Geometry::Ordinary(right)) = (left, right) else { return Err(ARGUMENT); };
        let value = if left_empty || right_empty {
            None
        } else {
            context.has_room()?;
            let covered = bridge::ordinary_distance_covered(left, right).map_err(kernel)?;
            bridge::ordinary_distance(left, right, context.outer(covered, DISTANCE_CONTROL)?, context.cancel()).map_err(kernel)?
        };
        let handle = match value {
            Some(value) => context.publish_work(Object::OrdinaryDistance(value), DISTANCE_CONTROL)?,
            None => { context.check_cancel()?; 0 },
        };
        out.write(handle);
        Ok(())
    }) }
}

/// Safety：有效独占上下文及按连续五个 Scalar 排列的可写互斥输出。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_ordinary_pair(
    ctx: *mut Opaque, owner: Handle, out: *mut [Scalar; 5],
) -> Status {
    // Safety：五个定位符与当前类型和代际绑定。它们按值复制，不需要源仍存活。
    unsafe { call(ctx, |context| {
        output(ctx, out)?;
        context.outer(0, DISTANCE_CONTROL + 2 * size_of::<[Scalar; 5]>() as u64)?;
        let Object::OrdinaryDistance(_) = context.get(owner)? else { return Err(HANDLE); };
        out.write(std::array::from_fn(|row| Scalar { owner, row: row as u64, table: ORDINARY_METRIC, field: 0 }));
        Ok(())
    }) }
}
