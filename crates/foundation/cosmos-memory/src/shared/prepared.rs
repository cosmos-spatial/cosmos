use core::mem::ManuallyDrop;
use core::ptr::NonNull;
use core::sync::atomic::AtomicUsize;
use std::alloc::{GlobalAlloc, System};
use cosmos_foundation::{Error, ErrorCode, Result};
use crate::{BufferElement, Frozen, OwnedBuffer};
use super::{SharedBuffer, SharedControlLayout, release};
use super::inner::SharedInner;

/// 唯一拥有尚未初始化的控制块；Drop只归还原块，不读取SharedInner。
/// 无Clone/Copy/Default，NonNull使其不具备Send/Sync。
pub struct PreparedControl<T: BufferElement> {
    pointer: NonNull<SharedInner<T>>,
    layout: SharedControlLayout<T>,
}

/// 唯一持有完整控制和封存载荷，尚未公开为可跨线程结果。
/// 只读，无克隆/解封/裸地址出口；NonNull保持!Send/!Sync。
pub struct UniqueShared<T: BufferElement> {
    pub(super) pointer: NonNull<SharedInner<T>>,
    pub(super) layout: SharedControlLayout<T>,
}

impl<T: BufferElement> PreparedControl<T> {
    /// 固定System取得完整非零控制块；null返回AllocationFailed。
    /// 成功立即形成唯一未初始化责任。O(1)库内控制工作，平台延迟不设界；
    /// 无默认全局分配器、失败abort、用户回调或半初始化对象。
    #[allow(unsafe_code)]
    pub fn try_allocate(layout: SharedControlLayout<T>) -> Result<Self> {
        // Safety：私有工厂的Layout精确为Sized SharedInner，size>0、二幂对齐
        // 且不超isize::MAX。System返回null不建立引用；非空只交给唯一
        // PreparedControl，尚不解引用为SharedInner，保存原Layout配对归还。
        let pointer = unsafe { <System as GlobalAlloc>::alloc(&System, layout.native()) };
        Self::settle_system_result(layout, pointer)
    }

    pub(super) fn settle_system_result(layout: SharedControlLayout<T>, pointer: *mut u8) -> Result<Self> {
        match NonNull::new(pointer.cast::<SharedInner<T>>()) {
            Some(pointer) => {
                #[cfg(test)]
                super::contract::count_control_allocate();
                Ok(Self { pointer, layout })
            }
            None => Err(Error::new(ErrorCode::AllocationFailed)),
        }
    }

    /// 消费控制块与唯一Frozen载荷，一次完整初始化后交UniqueShared。
    /// 先把self移入ManuallyDrop；完整局部inner与ptr::write按值参数均由
    /// shared_attach_control_cost覆盖。O(1)，无复制载荷、申请、失败或回调。
    #[allow(unsafe_code)]
    pub fn attach(self, payload: OwnedBuffer<T, Frozen>) -> UniqueShared<T> {
        let prepared = ManuallyDrop::new(self);
        let strong = AtomicUsize::new(1);
        let inner = SharedInner { strong, payload };
        // Safety：prepared独占同System完整对齐的未初始化SharedInner块，
        // 尚无任何引用或并发访问。inner每个字段已完整建立，ptr::write
        // 只写一个完整值，不读取旧字节、不析构旧值；write后才解释为
        // SharedInner。所有后继操作无失败，原PreparedControl不再析构，
        // 原ptr/Layout唯一交给UniqueShared，载荷owner也只移动一次。
        unsafe { prepared.pointer.as_ptr().write(inner) };
        UniqueShared { pointer: prepared.pointer, layout: prepared.layout }
    }
}

impl<T: BufferElement> Drop for PreparedControl<T> {
    #[allow(unsafe_code)]
    fn drop(&mut self) {
        // Safety：仅未attach的责任可到此；没有SharedInner值或活跃借用。
        // 保留原System/ptr/Layout且本责任唯一，恰好归还一次，不读未初始化
        // 字节、不调用payload析构。COSMOS清理不分配或回调。
        unsafe { <System as GlobalAlloc>::dealloc(&System, self.pointer.as_ptr().cast(), self.layout.native()) };
        #[cfg(test)]
        super::contract::count_control_release();
    }
}

impl<T: BufferElement> UniqueShared<T> {
    #[allow(unsafe_code)]
    fn inner(&self) -> &SharedInner<T> {
        // Safety：本值只来自完整attach，唯一持有期间块和Frozen载荷存活。
        // &self及返回省略寿命禁止移动/释放；只共享读取初始化字段，payload
        // 无写出口，计数仍为1，没有跨线程访问。
        unsafe { self.pointer.as_ref() }
    }

    /// 仅借出已初始化封存前缀；O(1)，寿命绑定此次借用，无申请。
    pub fn as_slice(&self) -> &[T] { self.inner().payload.as_slice() }
    pub fn len(&self) -> usize { self.inner().payload.len() }
    pub fn is_empty(&self) -> bool { self.len() == 0 }
    pub fn capacity(&self) -> usize { self.inner().payload.capacity() }
    /// 原载荷完整容量字节，零载荷为0，O(1)。
    pub fn payload_allocation_bytes(&self) -> u64 { self.inner().payload.allocation_bytes() }
    /// 完整控制申请字节，零载荷也保留，O(1)。
    pub fn control_allocation_bytes(&self) -> u64 { self.layout.allocation_bytes() }
    /// 载荷加控制完整字节；两合法Layout各<=isize::MAX，当前支持usize<=u64，
    /// 故总和<=2*isize::MAX<=u64::MAX，无回绕或新失败；O(1)。
    pub fn allocation_bytes(&self) -> u64 { self.inner().payload.allocation_bytes() + self.layout.allocation_bytes() }

    /// 最后无失败段转换最终句柄；只移交同ptr/Layout，无申请或计数变化。
    pub fn into_shared(self) -> SharedBuffer<T> {
        let unique = ManuallyDrop::new(self);
        SharedBuffer { pointer: unique.pointer, layout: unique.layout }
    }
}

impl<T: BufferElement> Drop for UniqueShared<T> {
    fn drop(&mut self) { release::destroy(self.pointer, self.layout); }
}

const _: () = assert!(usize::BITS <= u64::BITS);
