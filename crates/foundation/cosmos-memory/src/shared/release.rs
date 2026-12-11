use core::ptr::NonNull;
use std::alloc::{GlobalAlloc, System};
use crate::BufferElement;
use super::{SharedControlLayout, inner::SharedInner};

/// 仅唯一持有或最后一次计数归零后调用；先完整归还载荷再归还控制块。
/// 调用点均私有且维护已无任何活跃引用/handle，封闭元素无Drop回调；
/// O(1)库内控制工作，无新申请、日志或可失败步骤，平台释放延迟不设界。
#[allow(unsafe_code)]
pub(super) fn destroy<T: BufferElement>(pointer: NonNull<SharedInner<T>>, layout: SharedControlLayout<T>) {
    // Safety：pointer来自System同Layout且attach恰初始化一个SharedInner。
    // Unique独占或Release/Acquire最后持有判定保证无并发访问/借用；
    // drop_in_place恰结束这个完整值，payload的唯一Raw先按原参数归还，
    // 再用保留的控制ptr/Layout配对System.dealloc一次。无Weak、裸恢复
    // 或第二释放路径；控制仍存活到载荷析构完成，不读取未初始化尾部。
    unsafe {
        pointer.as_ptr().drop_in_place();
        <System as GlobalAlloc>::dealloc(&System, pointer.as_ptr().cast(), layout.native());
    }
    #[cfg(test)]
    super::contract::count_control_release();
}
