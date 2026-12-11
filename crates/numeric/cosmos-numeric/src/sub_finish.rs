//! 非负减法的末借位检查及唯一规范前缀完成，不反向扫描或补写。

use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use crate::{NaturalRef, natural_from_canonical_limbs};

/// 全 n 字完成且逐字不变量成立后，核末 borrow=0，再形成规范结果。
/// 先完整比较 A≥B 保证末 borrow 必为0；非零或 used>n 为 IIV，先于
/// 最后工厂的取消观察。前缀取值仍受检，工厂错误原样保持；差≤A 保证
/// bit(差)≤bit(A)，实际超 max_bits 为 IIV。零前缀为空，bit(0)=1。
/// O(1) 时间/空间，无申请/写入/反扫；返回仅借 output，无输入或取消
/// 状态寿命依赖。Err 无数值视图，私有候选须终止，不消费半成品。
pub(crate) fn finish_sub<'out>(output: &'out mut [u32], n: usize, borrow: u64, used: usize, max_bits: u64, cancel: CancellationToken<'_>) -> Result<NaturalRef<'out>> {
    let bad_borrow = borrow != 0;
    if bad_borrow { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    let bad_used = used > n;
    if bad_used { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    let final_view: &'out [u32] = output;
    let range = ..used;
    let found = final_view.get(range);
    let prefix = match found { Some(prefix) => prefix, None => return Err(Error::new(ErrorCode::InternalInvariantViolation)) };
    let constructed = natural_from_canonical_limbs(prefix, cancel);
    let natural = match constructed { Ok(natural) => natural, Err(error) => return Err(error) };
    let natural_ref = &natural;
    let bits = natural_ref.bit_len();
    let too_wide = bits > max_bits;
    if too_wide { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    Ok(natural)
}
