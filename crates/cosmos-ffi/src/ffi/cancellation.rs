use super::{CONTROL, Opaque, call, disjoint, settle, span};
use crate::cancellation::{CancelAllocation, CancelOwner};
use crate::status::Status;
use std::{panic::{AssertUnwindSafe, catch_unwind}, ptr::NonNull};

/// Safety：输出对齐、可写且由调用者独占。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_cancel_open(out: *mut *mut CancelAllocation) -> Status {
    settle(catch_unwind(AssertUnwindSafe(|| {
        span(out, 1)?;
        let owner = CancelOwner::new()?;
        // Safety：成功后将一个所有权引用交给 C，输出条件由调用者保证。
        unsafe { out.write(owner.into_raw()) };
        Ok(())
    })))
}

/// Safety：source 来自当前仍活的 C 取消源，调用期间 C 引用不会被关闭。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_cancel_request(source: *const CancelAllocation) -> Status {
    settle(catch_unwind(AssertUnwindSafe(|| {
        span(source, 1)?;
        // Safety：请求只共享访问取消原子，C 引用在此期间保活。
        unsafe { &*source }.request();
        Ok(())
    })))
}

/// Safety：source 来自仍活的 C 取消源；当前无并发请求或绑定此 C 引用。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_cancel_close(source: *mut CancelAllocation) -> Status {
    settle(catch_unwind(AssertUnwindSafe(|| {
        span(source, 1)?;
        // Safety：C 引用只转回一次，上下文各自持有的引用仍然有效。
        drop(unsafe { CancelOwner::from_raw(NonNull::new_unchecked(source)) });
        Ok(())
    })))
}

/// Safety：上下文有效且为本次独占。非空 source 的 C 引用在本次调用期间保活。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_set_cancel(ctx: *mut Opaque, source: *mut CancelAllocation) -> Status {
    // Safety：沿用上下文独占前件；绑定与解绑均保留已发布对象。
    unsafe { call(ctx, |context| {
        if !source.is_null() {
            disjoint(&span(ctx.cast::<crate::context::Context>(), 1)?, &span(source, 1)?)?;
        }
        context.set_cancel(NonNull::new(source), CONTROL)
    }) }
}
