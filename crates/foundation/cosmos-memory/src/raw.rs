use core::alloc::Layout;
use core::mem::{MaybeUninit, align_of, needs_drop, size_of};
use core::ptr::NonNull;
use std::alloc::{GlobalAlloc, System};

use cosmos_foundation::{Error, ErrorCode, Result};
use crate::{BufferElement, BufferLayout, Building, OwnedBuffer};

/// 唯一配对释放责任；非零指针只由固定 System 的同 Layout 申请形成。
/// 无 Clone/Copy/裸指针导出；NonNull 保持 !Send/!Sync，不增加跨线程权限。
pub(crate) struct RawAllocation<T> {
    pointer: NonNull<MaybeUninit<T>>,
    layout: Layout,
}

impl<T: BufferElement> RawAllocation<T> {
    /// 取得即形成唯一 owner；null 只返回 AllocationFailed，不产生半 owner。
    /// 零容量使用按 T 对齐的非空 dangling，跳过 System。O(1) 库内控制工作；
    /// 平台取得延迟不设界，不调用默认全局分配器或 handle_alloc_error。
    pub(crate) fn try_allocate(layout: BufferLayout<T>) -> Result<OwnedBuffer<T, Building>> {
        Ok(OwnedBuffer::from_allocation(Self::allocate(layout.native())?))
    }

    pub(crate) fn allocation_bytes(&self) -> u64 {
        // 封闭拥有路径只接受以 u64 形成的受检 BufferLayout。
        self.layout.size() as u64
    }
}

impl<T> RawAllocation<T> {
    pub(crate) fn allocate_scratch(capacity: usize) -> Result<Self> {
        Self::allocate(scratch_layout::<T>(capacity)?)
    }

    /// 仅接受 `Layout::array::<T>` 或等价的 `BufferLayout<T>`，且 T 非零大小。
    #[allow(unsafe_code)]
    fn allocate(layout: Layout) -> Result<Self> {
        if layout.size() == 0 {
            return Ok(Self { pointer: NonNull::dangling(), layout });
        }
        #[cfg(test)]
        count_allocation();
        // Safety：两处调用均以 T 的实际对齐和完整非零字节数形成 Layout，
        // 大小不超过 isize::MAX。该私有路径只调用 System，null 不形成 owner。
        let pointer = unsafe { <System as GlobalAlloc>::alloc(&System, layout) };
        Self::settle_system_result(layout, pointer)
    }

    /// 生产与私有 null 反例共用的结算；非空参数只来自上面的 System 调用。
    fn settle_system_result(layout: Layout, pointer: *mut u8) -> Result<Self> {
        match NonNull::new(pointer.cast::<MaybeUninit<T>>()) {
            Some(pointer) => Ok(Self { pointer, layout }),
            None => Err(Error::new(ErrorCode::AllocationFailed)),
        }
    }

    pub(crate) fn capacity(&self) -> usize {
        self.layout.size() / size_of::<T>()
    }

    /// 从同一存活 allocation 建立共享 MaybeUninit 视图，不承诺初始化。
    #[allow(unsafe_code)]
    pub(crate) fn storage(&self) -> &[MaybeUninit<T>] {
        // Safety：非零pointer来自同一System块，原Layout为capacity*size(T)，
        // 对齐align(T)，字节数<=isize::MAX；有效块保证地址末端不回绕。
        // 每槽MaybeUninit<T>允许未初始化；无跨块拼接。零容量的dangling
        // 非空且按T对齐，长度零不访问字节。当前&self及返回省略寿命保持
        // owner/原块存活并禁止冲突写入/释放；多个共享视图彼此兼容。
        unsafe { core::slice::from_raw_parts(self.pointer.as_ptr(), self.capacity()) }
    }

    /// 从同一存活 allocation 建立独占 MaybeUninit 视图。
    #[allow(unsafe_code)]
    pub(crate) fn storage_mut(&mut self) -> &mut [MaybeUninit<T>] {
        // Safety：单块、非空对齐、完整长度/地址界与零容量证明同storage。
        // &mut self以及返回省略寿命给出整个视图期间的排他性，禁止任何
        // 冲突共享/独占访问、移动或释放。尚未初始化的槽只以MaybeUninit表示。
        unsafe { core::slice::from_raw_parts_mut(self.pointer.as_ptr(), self.capacity()) }
    }
}

/// TypedScratch 规划和实际申请共用同一完整布局形成，无析构及零大小元素。
pub(crate) fn scratch_layout<T>(capacity: usize) -> Result<Layout> {
    if size_of::<T>() == 0 || needs_drop::<T>() {
        return Err(Error::new(ErrorCode::ContractMismatch));
    }
    Layout::array::<T>(capacity).map_err(|_| Error::new(ErrorCode::RepresentationCapacityExceeded))
}

impl<T> Drop for RawAllocation<T> {
    #[allow(unsafe_code)]
    fn drop(&mut self) {
        if self.layout.size() != 0 {
            // Safety：非零块仅由同System/同Layout取得，字段私有且Raw唯一。
            // 当前析构前所有原生引用均已结束，无into_raw或转移释放责任入口。
            // 保留原ptr与原Layout，恰好配对一次；所有上层 owner 排除需要 Drop 的 T。
            // COSMOS此路径不申请、格式化、记录日志或回调，零容量不会到达此处。
            unsafe { <System as GlobalAlloc>::dealloc(&System, self.pointer.as_ptr().cast(), self.layout) };
            #[cfg(test)]
            count_deallocation();
        }
    }
}

/// Runtime固定控制规划所需的实际Raw布局大小；O(1)，不取得存储。
pub fn owned_allocation_control_size<T: BufferElement>() -> usize {
    size_of::<RawAllocation<T>>()
}

/// 同一私有Raw类型的实际对齐；O(1)，不是跨版本ABI承诺。
pub fn owned_allocation_control_alignment<T: BufferElement>() -> usize {
    align_of::<RawAllocation<T>>()
}

#[cfg(test)]
std::thread_local! {
    static COUNTS: core::cell::Cell<(u64, u64)> = const { core::cell::Cell::new((0, 0)) };
}

#[cfg(test)]
fn count_allocation() { COUNTS.with(|counts| { let (a, d) = counts.get(); counts.set((a + 1, d)); }); }
#[cfg(test)]
fn count_deallocation() { COUNTS.with(|counts| { let (a, d) = counts.get(); counts.set((a, d + 1)); }); }
#[cfg(test)]
pub(crate) fn counts() -> (u64, u64) { COUNTS.with(core::cell::Cell::get) }
#[cfg(test)]
pub(crate) fn null_result<T: BufferElement>(layout: BufferLayout<T>) -> Result<OwnedBuffer<T, Building>> {
    RawAllocation::settle_system_result(layout.native(), core::ptr::null_mut()).map(OwnedBuffer::from_allocation)
}
