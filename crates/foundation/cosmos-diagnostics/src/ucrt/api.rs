//! 同控制流的私有静态适配；真实实例不保留实参或额外状态。

use core::ffi::{c_int, c_uint, c_void};
use super::ffi::{self, UcrtFile};

/// 八操作的同步后端合同。
///
/// # Safety
/// Rust适配自身不得panic/unwind、注册处理器、主动调用用户代码、切换执行
/// 上下文、保存实参供返回后使用或取得其所有权。CRT可按合同调用宿主处理器；
/// 处理器不得跨非unwind ABI展开、跨Rust帧longjmp或破坏活动对象、缓冲、
/// locale调用状态及thread/fiber/FLS。get只写有效int槽；八操作同步同实例。
/// lock正常返回才建立持锁事实，unlock恰好结束该事实。真实实现的CRT/
/// FILE/锁/外部缓冲及同步I/O关联遵守共同寿命与别名不变量，主动拆卸方
/// 协调活动调用；本trait不签发部署凭据。所有方法时间/平台内部成本
/// 属具名边界，Rust 适配的控制时间和额外空间均 O(1)。
pub(crate) unsafe trait Backend {
    /// # Safety
    /// CRT 已初始化且保持存活，同 appstate/thread/fiber；查询不修改模式。
    unsafe fn query_new_mode(&mut self) -> c_int;
    /// # Safety
    /// value指向本次调用可写且存活的c_int，保持同CRT/appstate及执行上下文。
    unsafe fn get_errno(&mut self, value: *mut c_int) -> c_int;
    /// # Safety
    /// 同合法上下文；value来自成功get，保持原errno。mode0属于恢复支持。
    unsafe fn set_errno(&mut self, value: c_int) -> c_int;
    /// # Safety
    /// 仅传索引2；成功set建立活PTD，CRT标准流对象及锁处于合法生命周期。
    unsafe fn iob(&mut self, index: c_uint) -> *mut UcrtFile;
    /// # Safety
    /// stream 为本实例活 stderr；当前未持该 guard 的锁，不发生上下文迁移。
    unsafe fn lock(&mut self, stream: *mut UcrtFile);
    /// # Safety
    /// 已持同流锁；buffer实际读前缀已初始化、可读count字节且与可写缓冲
    /// 不重叠，size固定1；存储及同步I/O关联保活到调用完成，借用保持到解锁。
    unsafe fn write(&mut self, buffer: *const c_void, size: usize, count: usize, stream: *mut UcrtFile) -> usize;
    /// # Safety
    /// 已持同流锁，流及同步描述符/句柄/缓冲满足共同寿命合同。
    /// 完整write后才flush是worker必须保持的控制合同，不是fflush自身安全前件。
    unsafe fn flush(&mut self, stream: *mut UcrtFile) -> c_int;
    /// # Safety
    /// 同线程/执行上下文恰持本实例的同流锁，仅配对解锁一次。
    unsafe fn unlock(&mut self, stream: *mut UcrtFile);
}

pub(crate) struct Ucrt;

// Safety：适配只直接尾调用准确ABI，不保存/接管实参、不注册或主动引入回调，
// 不迁移上下文；不宣称CRT从不调用宿主处理器。具名TCB及外部设施维护共同
// CRT/appstate、对象/缓冲/同步关联寿命和别名合同；mode0为输出/恢复支持。
unsafe impl Backend for Ucrt {
    unsafe fn query_new_mode(&mut self) -> c_int {
        // Safety：由 worker 的完整宿主合同提供 CRT 与执行上下文。
        unsafe { ffi::_query_new_mode() }
    }
    unsafe fn get_errno(&mut self, value: *mut c_int) -> c_int {
        // Safety：worker传当前调用存活可写的本地c_int槽，保持同执行上下文。
        unsafe { ffi::_get_errno(value) }
    }
    unsafe fn set_errno(&mut self, value: c_int) -> c_int {
        // Safety：worker仅在get成功后传原值，保持同合法执行上下文。
        unsafe { ffi::_set_errno(value) }
    }
    unsafe fn iob(&mut self, index: c_uint) -> *mut UcrtFile {
        // Safety：worker仅在set成功后取索引2，CRT对象的共同生命周期保持。
        unsafe { ffi::__acrt_iob_func(index) }
    }
    unsafe fn lock(&mut self, stream: *mut UcrtFile) {
        // Safety：guard 私有 acquire 在确认非空和宿主有效流前件后调用。
        unsafe { ffi::_lock_file(stream) }
    }
    unsafe fn write(&mut self, buffer: *const c_void, size: usize, count: usize, stream: *mut UcrtFile) -> usize {
        // Safety：guard 保持同流锁；slice 可读性与寿命由 worker 保持。
        unsafe { ffi::_fwrite_nolock(buffer, size, count, stream) }
    }
    unsafe fn flush(&mut self, stream: *mut UcrtFile) -> c_int {
        // Safety：仅在完整写后由仍持同流锁的 guard 调用。
        unsafe { ffi::_fflush_nolock(stream) }
    }
    unsafe fn unlock(&mut self, stream: *mut UcrtFile) {
        // Safety：仅由私有 guard 的 Drop 在同执行上下文配对调用。
        unsafe { ffi::_unlock_file(stream) }
    }
}
