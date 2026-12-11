//! 私有同流锁的普通退出守卫；raw pointer 自然使其不具备 Send/Sync。

use core::ffi::c_void;
use super::{api::Backend, ffi::UcrtFile};
use crate::StderrOutcome;

pub(crate) struct LockedFile<'a, B: Backend> {
    api: &'a mut B,
    stream: *mut UcrtFile,
}

impl<'a, B: Backend> LockedFile<'a, B> {
    /// 锁正常返回后才创建唯一 guard；时间及额外控制空间 O(1)。
    ///
    /// # Safety
    /// api 满足 Backend 实现义务；stream 为同实例活流，宿主及执行上下文
    /// 满足worker共同对象/上下文合同，guard不逃逸或迁移。适配不注册/主动
    /// 调用用户回调；CRT处理器仍遵守非unwind ABI、不越Rust帧longjmp和
    /// 活动对象/locale/thread/fiber/FLS义务；外部终止不是正常返回。
    pub(super) unsafe fn acquire(api: &'a mut B, stream: *mut UcrtFile) -> Self {
        // Safety：调用者提供有效流和同上下文；正常返回后建立持锁事实。
        unsafe { api.lock(stream) };
        let guard = Self { api, stream };
        guard
    }

    /// 一次写，只有完整返回才一次刷；所有普通返回由 Drop 解锁。
    ///
    /// # Safety
    /// buffer实际前缀初始化、可读len字节且不与可写流缓冲别名，保持到
    /// 本guard销毁；同步描述符/句柄保活到调用完成，同流锁由私有acquire建立。
    /// 不补写、不重试；大于 len 的防御性返回同样拒绝。Rust 控制 O(1)，
    /// 实际写入成本由具名 CRT 边界承担，不声称平台内部费用为零。
    pub(super) unsafe fn write_and_flush(&mut self, buffer: *const c_void, len: usize) -> StderrOutcome {
        let api_ref = &mut *self.api;
        let stream = self.stream;
        // Safety：私有构造保持同流锁，buffer/len 由 worker 的 slice 给出。
        let written = unsafe { api_ref.write(buffer, 1, len, stream) };
        let incomplete = written != len;
        if incomplete { return StderrOutcome::WriteNotComplete; }
        // Safety：完整写成功且仍持同流锁，流/描述符/缓冲持续有效。
        let flush_status = unsafe { api_ref.flush(stream) };
        let flush_failed = flush_status != 0;
        if flush_failed { StderrOutcome::FlushFailed } else { StderrOutcome::WrittenAndFlushed }
    }
}

impl<B: Backend> Drop for LockedFile<'_, B> {
    fn drop(&mut self) {
        let api_ref = &mut *self.api;
        let stream = self.stream;
        // Safety：唯一私有 acquire 正常返回才创建此值；不可复制/逃逸，rawptr
        // 阻止跨线程移动，worker 同作用域销毁，故仍恰持本实例同流锁。
        unsafe { api_ref.unlock(stream) };
    }
}
