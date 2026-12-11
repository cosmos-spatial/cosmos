//! 借用、封闭拥有缓冲和定容暂存共用的初始化归纳、写入与取消规则。
//!
//! 所有调用者维持 initialized 不超过切片长度且每个前缀槽已写入合法 T；
//! 此模块不建立裸地址引用，不拥有存储，不保存第二份长度事实。

use core::mem::MaybeUninit;

use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use crate::BufferElement;

/// 只转换已证明初始化的共享前缀，寿命绑定输入引用；O(1)，无申请。
#[allow(unsafe_code)]
pub(crate) fn as_slice<T>(storage: &[MaybeUninit<T>], initialized: usize) -> &[T] {
    // Safety：Buffer/OwnedBuffer/TypedScratch 唯一构造均以零长度开始；append/fill_step
    // 先写合法 T 再增长唯一长度，truncate 只缩短；字段私有且无其他扩长入口。
    // 前缀不超过合法来源切片，借用禁止冲突写入及释放。
    // 零前缀继承来源合法指针；返回寿命绑定共享来源，允许同时共享读取。
    unsafe { storage[..initialized].assume_init_ref() }
}

/// 只转换已证明初始化的独占前缀，寿命绑定输入引用；O(1)，无申请。
#[allow(unsafe_code)]
pub(crate) fn as_mut_slice<T>(storage: &mut [MaybeUninit<T>], initialized: usize) -> &mut [T] {
    // Safety：初始化归纳与 as_slice 相同；独占来源切片及返回省略寿命阻止
    // 冲突访问/移动/释放。只转换 initialized 前缀，合法 T 的安全写入保持
    // 有效性；零长度继承来源合法性，不把未初始化尾部导出为 T。
    unsafe { storage[..initialized].assume_init_mut() }
}

/// 追加后立即更新唯一外借长度；满容量返回表示容量错误且保持原状。
/// 时间、额外空间 O(1)，无申请/回调；调用者保持模块初始化不变量。
pub(crate) fn append<T>(storage: &mut [MaybeUninit<T>], initialized: &mut usize, value: T) -> Result<()> {
    if *initialized == storage.len() {
        return Err(Error::new(ErrorCode::RepresentationCapacityExceeded));
    }
    storage[*initialized].write(value);
    *initialized += 1;
    Ok(())
}

/// 只缩短唯一长度；大于原长度返回 IIV，O(1)，不读取或释放旧尾部。
pub(crate) fn truncate(initialized: &mut usize, new_len: usize) -> Result<()> {
    if new_len > *initialized {
        return Err(Error::new(ErrorCode::InternalInvariantViolation));
    }
    *initialized = new_len;
    Ok(())
}

/// 反复执行受审单步；末段完成立即返回，不额外轮询取消。
/// 写入 N 个元素为 O(N) 时间、O(1) 额外空间，无申请或回调。
pub(crate) fn fill_to<T: BufferElement>(storage: &mut [MaybeUninit<T>], initialized: &mut usize, target: usize, value: T, cancellation: CancellationToken<'_>) -> Result<()> {
    loop {
        fill_step(storage, initialized, target, value, cancellation)?;
        if *initialized == target {
            return Ok(());
        }
    }
}

/// 先取消、再参数、最后写至多256个元素，每次写后更新唯一长度。
/// 错误/取消保持准确已完成前缀；先证 initialized<=target<=capacity，
/// 差与末端和均可表示。O(1) 有界时间/空间，无段中轮询或调用方回调。
pub(crate) fn fill_step<T: BufferElement>(storage: &mut [MaybeUninit<T>], initialized: &mut usize, target: usize, value: T, cancellation: CancellationToken<'_>) -> Result<()> {
    if cancellation.is_cancelled() {
        return Err(Error::new(ErrorCode::Cancelled));
    }
    if target < *initialized {
        return Err(Error::new(ErrorCode::InternalInvariantViolation));
    }
    if target > storage.len() {
        return Err(Error::new(ErrorCode::RepresentationCapacityExceeded));
    }
    let end = *initialized + core::cmp::min(target - *initialized, 256);
    while *initialized < end {
        storage[*initialized].write(value);
        *initialized += 1;
    }
    Ok(())
}
