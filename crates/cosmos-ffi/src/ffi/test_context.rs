//! C ABI 测试使用真实 open 分配的上下文。内核设置与导出调用严格交替。
use crate::{context::Context, ffi::{Opaque, call, cosmos_v1_close, cosmos_v1_open}, status::OK};

/// 裸指针字段使测试所有者留在创建线程。非复制，只有 Drop 负责关闭。
pub(super) struct Opened(*mut Opaque);

impl Opened {
    pub(super) fn new() -> Self {
        let mut ptr = std::ptr::null_mut();
        // Safety：输出是本线程独占、对齐且可写的一个指针槽。
        assert_eq!(unsafe { cosmos_v1_open(&mut ptr) },OK);
        assert!(!ptr.is_null());
        Self(ptr)
    }

    /// 仅供下一次同步导出使用，不跨 with 或析构保留。
    pub(super) fn raw(&mut self) -> *mut Opaque { self.0 }

    /// 闭包结束前不能重入同一上下文。返回值的类型独立于本次借用。
    pub(super) fn with<T>(&mut self, run: impl FnOnce(&mut Context) -> T) -> T {
        let mut value = None;
        // Safety：本 DLL 成功 open，原线程独占，借用在同步返回前结束。
        let result = unsafe {
            call(self.0, |context| {
                value = Some(run(context));
                Ok(())
            })
        };
        // call 捕获的内部断言失败也必须使本测试失败。
        assert_eq!(result,OK);
        value.expect("调用成功必须执行闭包")
    }
}

impl Drop for Opened {
    fn drop(&mut self) {
        // Safety：唯一所有者在原线程关闭一次，没有仍存活的调用或引用。
        let status = unsafe { cosmos_v1_close(self.0) };
        if !std::thread::panicking() { assert_eq!(status,OK); }
    }
}
