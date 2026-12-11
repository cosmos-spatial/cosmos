//! 新数值路径的取消观察及受检单字读取；错误不伪装为数学值。

use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};

/// 观察调用的取消状态，已请求时返回空上下文 Cancelled。
/// 时间/额外空间 O(1)，无申请、写入、回调或权限转移；token 的共享状态
/// 必须活到观察结束。空 token 恒成功，不给取消响应时延承诺。
pub(crate) fn observe(cancel: CancellationToken<'_>) -> Result<()> {
    let cancelled = cancel.is_cancelled();
    if cancelled { Err(Error::new(ErrorCode::Cancelled)) } else { Ok(()) }
}

/// 受检读取已初始化切片的一字，越界返回空上下文 IIV。
/// 正常算法先证明 index 在范围内，仍由安全 get 维护实际读取边界。
/// 精确 u32，无截断；时间/额外空间 O(1)，只读共享借用、不申请或保存借用。
pub(crate) fn read_u32(slice: &[u32], index: usize) -> Result<u32> {
    let found = slice.get(index);
    match found {
        Some(&value) => Ok(value),
        None => Err(Error::new(ErrorCode::InternalInvariantViolation)),
    }
}

/// 受检写入一个已初始化元素，越界为 IIV；不扩大初始化范围或签发算术完成。
/// 调用方须独占 output；只在 get_mut 成功后写值，不申请、不读取旧值。
/// 精确 u32，时间/额外空间 O(1)，借用只在调用内有效，无共享可写状态。
pub(crate) fn write_u32(output: &mut [u32], index: usize, value: u32) -> Result<()> {
    let write_view = &mut *output;
    let found = write_view.get_mut(index);
    match found {
        Some(slot) => { *slot = value; Ok(()) }
        None => Err(Error::new(ErrorCode::InternalInvariantViolation)),
    }
}
