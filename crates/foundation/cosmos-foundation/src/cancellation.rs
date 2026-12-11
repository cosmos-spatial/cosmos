use core::sync::atomic::{AtomicBool, Ordering};

/// 只单调请求停止的共享状态，当前目标要求支持原子 bool。
///
/// 不发布其他数据、不授予资源释放或提交权限。请求后仍须等调用结束才能
/// 释放其输入与工作存储；不承诺观察请求的固定时延。没有复位操作。
pub struct CancellationState {
    requested: AtomicBool,
}

impl CancellationState {
    /// 建立尚未请求取消的状态；时间、额外空间 O(1)，无分配或 panic。
    pub const fn new() -> Self {
        Self { requested: AtomicBool::new(false) }
    }

    /// 幂等地请求停止；时间、额外空间 O(1)，可由多个线程同时调用。
    ///
    /// Relaxed 只承载独立的停止谓词，不为工作数据建立同步或完成保证。
    pub fn request_cancel(&self) {
        self.requested.store(true, Ordering::Relaxed);
    }

    /// 借用当前状态，不延长它或任何工作存储的寿命。
    ///
    /// 时间、额外空间 O(1)，无分配或 panic；不同调用可以显式共享此状态。
    pub fn token(&self) -> CancellationToken<'_> {
        CancellationToken { state: Some(self) }
    }
}

/// 复制只复制对同一取消状态的借用，不取得复位、提交或释放权限。
#[derive(Copy, Clone)]
pub struct CancellationToken<'a> {
    state: Option<&'a CancellationState>,
}

impl CancellationToken<'_> {
    /// 建立恒不取消的空 token；时间、额外空间 O(1)，无分配或 panic。
    pub const fn empty() -> Self {
        Self { state: None }
    }

    /// 调用为当前令牌借用的外部状态字节数。令牌值本身由调用方另计。
    pub const fn borrowed_state_bytes(self) -> usize {
        if self.state.is_some() { core::mem::size_of::<CancellationState>() } else { 0 }
    }

    /// 观察当前停止谓词；空 token 恒为 false，时间、额外空间 O(1)。
    ///
    /// Relaxed 读取不发布或接收工作数据，也不证明关联调用已经结束。
    /// 无分配或 panic；与并发请求兼容，不承诺固定观察时延。
    pub fn is_cancelled(self) -> bool {
        match self.state {
            Some(state) => state.requested.load(Ordering::Relaxed),
            None => false,
        }
    }
}
