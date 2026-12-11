use core::sync::atomic::AtomicUsize;
use crate::{BufferElement, Frozen, OwnedBuffer};

/// 一个完整控制块内唯一计数和唯一载荷owner；初始化后仅计数可变。
/// 无Weak、可写载荷、回调或自引用；销毁先结束payload再归还控制块。
pub(super) struct SharedInner<T: BufferElement> {
    pub(super) strong: AtomicUsize,
    pub(super) payload: OwnedBuffer<T, Frozen>,
}
