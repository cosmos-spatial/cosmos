//! C 取消源和上下文共同拥有同一物理块，最后一个引用释放该块。
use crate::status::{ALLOCATION, LIMIT, Result};
use cosmos_api::CancellationState;
use std::{
    alloc::{GlobalAlloc, Layout, System},
    ptr::NonNull,
    sync::atomic::{AtomicUsize, Ordering, fence},
};

pub(crate) struct CancelAllocation {
    references: AtomicUsize,
    state: CancellationState,
}

pub(crate) struct CancelOwner(NonNull<CancelAllocation>);

impl CancelOwner {
    pub(crate) const BYTES: u64 = Layout::new::<CancelAllocation>().size() as u64;

    pub(crate) fn new() -> Result<Self> {
        // Safety：固定非零布局；成功后独占该分配，直至通过 C 或上下文转交引用。
        let ptr = NonNull::new(unsafe { System.alloc(Layout::new::<CancelAllocation>()) }.cast::<CancelAllocation>())
            .ok_or(ALLOCATION)?;
        // Safety：地址指向足够大且对齐的未初始化块。
        unsafe { ptr.as_ptr().write(CancelAllocation {
            references: AtomicUsize::new(1),
            state: CancellationState::new(),
        }) };
        Ok(Self(ptr))
    }

    pub(crate) fn into_raw(self) -> *mut CancelAllocation {
        let ptr = self.0.as_ptr();
        std::mem::forget(self);
        ptr
    }

    /// Safety：raw 来自 into_raw，此转回独占 C 侧拥有的一个引用。
    pub(crate) unsafe fn from_raw(raw: NonNull<CancelAllocation>) -> Self { Self(raw) }

    pub(crate) fn matches(&self, ptr: NonNull<CancelAllocation>) -> bool { self.0 == ptr }

    /// Safety：ptr 由仍存活的 C 取消源持有，且调用期间该 C 引用不会被关闭。
    pub(crate) unsafe fn retain(ptr: NonNull<CancelAllocation>) -> Result<Self> {
        // Safety：已有 C 引用确保整个原子增计期间分配仍活。
        unsafe { ptr.as_ref() }.references
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |count| count.checked_add(1))
            .map_err(|_| LIMIT)?;
        Ok(Self(ptr))
    }

    pub(crate) fn state(&self) -> &CancellationState {
        // Safety：self 持有引用，所借状态的寿命受 self 约束。
        &unsafe { self.0.as_ref() }.state
    }
}

impl CancelAllocation {
    /// 仅请求停止。共享 C 引用可同时请求或绑定，关闭须由 C 调用者同步。
    pub(crate) fn request(&self) { self.state.request_cancel(); }
}

impl Drop for CancelOwner {
    fn drop(&mut self) {
        // Safety：析构开始时仍持有本引用。减计前不允许最后一个引用释放。
        if unsafe { self.0.as_ref() }.references.fetch_sub(1, Ordering::Release) == 1 {
            fence(Ordering::Acquire);
            // Safety：只有观察到 1 的线程归还此块，其他拥有者的访问已结束。
            unsafe { System.dealloc(self.0.as_ptr().cast(), Layout::new::<CancelAllocation>()) };
        }
    }
}
