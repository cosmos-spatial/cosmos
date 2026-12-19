//! 原始 C 指针检查、上下文独占访问与跨边界展开处理。
mod display;
mod distance;
mod cancellation;
pub(crate) mod advanced;
mod exact;
mod geometry;
mod grid;
mod material;
mod parts;
mod point;
mod rational;
mod query;
#[cfg(test)]
mod test_context;
mod topology;
mod views;

use crate::{
    abi::{Fragment, GridEdge, GridPoint, Handle},
    context::Context,
    object::Object,
    status::{ALLOCATION, ARGUMENT, CLOSED, OK, PANIC, Result, Status},
};
use std::{
    alloc::{GlobalAlloc, Layout, System},
    mem::{align_of, size_of},
    ops::Range,
    panic::{AssertUnwindSafe, catch_unwind},
    ptr::{self, NonNull},
};

#[global_allocator]
static SYSTEM: System = System;

// 本层一次同步调用的固定控制包络。间接参数、借用描述符、转换记录、
// 返回移交槽及展开的受控值均有界。完整平台调用栈不由此数值推导。
const CONTROL: u64 = size_of::<(
    [usize; 192],
    [Range<usize>; 12],
    [Vec<u8>; 16],
    [Context; 3],
    [Object; 4],
    [GridEdge; 8],
    [GridPoint; 8],
    [Fragment; 8],
)>() as u64;

#[repr(C)]
pub(crate) struct Opaque {
    private: [u8; 0],
}

#[unsafe(no_mangle)]
pub extern "C" fn cosmos_v1_version() -> u32 {
    1
}

/// Safety：输出须可写一个对齐指针，不与其他存活借用冲突。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_open(out: *mut *mut Opaque) -> Status {
    settle(catch_unwind(AssertUnwindSafe(|| {
        span(out, 1)?;
        let context = Context::new(CONTROL)?;
        let layout = Layout::new::<Context>();
        // Safety：非零固定布局已随上下文预检。System 失败返回 null。
        let p =
            NonNull::new(unsafe { SYSTEM.alloc(layout) }.cast::<Context>()).ok_or(ALLOCATION)?;
        // Safety：p 唯一且有足够空间并正确对齐。out 的实际可写性由 C 前件保证。
        unsafe {
            p.as_ptr().write(context);
            out.write(p.as_ptr().cast());
        }
        Ok(())
    })))
}

/// Safety：非空 ctx 来自本 DLL 最近一次成功 open，仍存活且由本次调用独占。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_close(ctx: *mut Opaque) -> Status {
    settle(catch_unwind(AssertUnwindSafe(|| {
        let raw = ctx.cast::<Context>();
        span(raw, 1)?;
        let allocation = ContextAllocation(raw);
        // Safety：上下文独占且只关闭一次，allocation 在析构完成或展开后释放外壳。
        unsafe { ptr::drop_in_place(raw) };
        drop(allocation);
        Ok(())
    })))
}

struct ContextAllocation(*mut Context);

impl Drop for ContextAllocation {
    fn drop(&mut self) {
        // Safety：外壳唯一来自 open 的同一 System 与 Layout。字段由 close 先析构。
        unsafe { SYSTEM.dealloc(self.0.cast(), Layout::new::<Context>()) };
    }
}

/// Safety：同 close 的来源及独占前件。成功释放后旧对象句柄失效。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_release(ctx: *mut Opaque, handle: Handle) -> Status {
    // Safety：沿用独占、有效的上下文前件。
    unsafe { call(ctx, |context| context.release(handle)) }
}

/// @brief 建立单次独占访问并拦住 Rust 展开。退出前销毁所有调用内借用。
/// Safety：同 close 的来源和独占前件。ctx 在调用期间不会被释放。
unsafe fn call(ctx: *mut Opaque, body: impl FnOnce(&mut Context) -> Result<()>) -> Status {
    let raw = ctx.cast::<Context>();
    if let Err(status) = span(raw, 1) {
        return status;
    }
    // Safety：address 检查先于构造引用，其余访问有效性和排他性由 C 前件保证。
    let context = unsafe { &mut *raw };
    if context.poisoned {
        return CLOSED;
    }
    match catch_unwind(AssertUnwindSafe(|| body(context))) {
        Ok(result) => result.map_or_else(|status| status, |()| OK),
        Err(payload) => {
            context.poisoned = true;
            drop(payload);
            PANIC
        }
    }
}

/// Safety：同 call 的有效独占上下文前件。
unsafe fn work(ctx: *mut Opaque, body: impl FnOnce(&mut Context) -> Result<()>) -> Status {
    // Safety：取消裁决位于可用上下文检查之后、所有业务输入之前。
    unsafe { call(ctx, |context| {
        context.check_cancel()?;
        body(context)
    }) }
}

fn settle(result: std::thread::Result<Result<()>>) -> Status {
    match result {
        Ok(result) => result.map_or_else(|status| status, |()| OK),
        Err(payload) => {
            drop(payload);
            PANIC
        }
    }
}

/// 验证 C 侧可机械判定的地址和尺寸。映射、初始化、单一活分配与排他性是 C 前件。
fn span<T>(pointer: *const T, count: usize) -> Result<Range<usize>> {
    if count == 0 {
        return Ok(0..0);
    }
    let start = pointer.addr();
    let bytes = size_of::<T>().checked_mul(count).ok_or(ARGUMENT)?;
    if start == 0 || start % align_of::<T>() != 0 || bytes > isize::MAX as usize {
        return Err(ARGUMENT);
    }
    Ok(start..start.checked_add(bytes).ok_or(ARGUMENT)?)
}

fn disjoint(left: &Range<usize>, right: &Range<usize>) -> Result<()> {
    if left.start < right.end && right.start < left.end {
        Err(ARGUMENT)
    } else {
        Ok(())
    }
}

/// Safety：已检查 span。单一、有效、已初始化的 C 数组在回调期间只读。
unsafe fn with_input<T, U>(
    pointer: *const T,
    count: usize,
    use_slice: impl FnOnce(&[T]) -> U,
) -> U {
    let slice = if count == 0 {
        &[]
    } else {
        // Safety：调用方满足本函数前件。切片借用限制在本次回调。
        unsafe { std::slice::from_raw_parts(pointer, count) }
    };
    use_slice(slice)
}
