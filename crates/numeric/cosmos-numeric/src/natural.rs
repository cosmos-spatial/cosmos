//! 规范非负数及其唯一形成入口；合法表示不证明上游算术已经完成。

use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_foundation::checked::{checked_usize_to_u64, checked_mul, checked_add};
use crate::common::{observe, read_u32};

/// 只读规范自然数：低字在前，值为 Σlimbs[i]·2^(32i)。
/// 空片唯一表示零，bit(0)=1；非空最高字非零，bits 为准确位长。
/// 私有字段仅由本文件工厂形成；借用绑定输入而不绑定取消状态。
/// 可共享只读别名，无 owner、默认值、复制/排序 trait 或已完成算术凭据。
pub struct NaturalRef<'a> {
    limbs: &'a [u32],
    bits: u64,
}

impl NaturalRef<'_> {
    /// 借出同一规范范围，寿命不超过当前共享借用；O(1)，不申请或写入。
    pub fn limbs(&self) -> &[u32] { self.limbs }

    /// 读取准确缓存位长，零返回 1；O(1)，不申请或观察取消。
    pub fn bit_len(&self) -> u64 { self.bits }
}

/// 从严格规范的只读 limbs 建立精确非负数，入口先观察取消。
///
/// 空片成功为零；非空最高字为零返回空上下文 IIV，不裁高零。
/// 位长换算或乘加不可表示返回 RepresentationCapacityExceeded。
/// n>0 才求 n−1；top≠0 保证 leading≤31 和 high∈[1,32]。
/// 低 i 字之和小于 2^(32i)，故最高字贡献决定准确位长，无 128 位截断。
/// 时间/额外空间 O(1)，无申请或写入；输入必须在返回视图最后使用前存活，
/// token 只需在调用内存活，可共享只读输入；不认证某次写算术的完成状态。
pub fn natural_from_canonical_limbs<'a, 'c>(limbs: &'a [u32], cancel: CancellationToken<'c>) -> Result<NaturalRef<'a>> {
    let observed = observe(cancel);
    match observed { Ok(()) => (), Err(error) => return Err(error) }
    let n = limbs.len();
    let empty = n == 0;
    if empty {
        let assembled = NaturalRef { limbs, bits: 1 };
        return Ok(assembled);
    }
    let i = n - 1;
    let top_read = read_u32(limbs, i);
    let top = match top_read { Ok(top) => top, Err(error) => return Err(error) };
    let invalid_top = top == 0;
    if invalid_top { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    let converted = checked_usize_to_u64(i);
    let i64 = match converted {
        Some(i64) => i64,
        None => return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)),
    };
    let leading = top.leading_zeros();
    let high = 32_u32 - leading;
    let high64 = high as u64;
    let product = checked_mul(i64, 32);
    let prefix = match product {
        Some(prefix) => prefix,
        None => return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)),
    };
    let sum = checked_add(prefix, high64);
    let bits = match sum {
        Some(bits) => bits,
        None => return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)),
    };
    let assembled = NaturalRef { limbs, bits };
    Ok(assembled)
}
