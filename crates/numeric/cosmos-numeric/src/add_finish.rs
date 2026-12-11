//! 末进位和唯一规范前缀完成；初始化尾部不是数值的一部分。

use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use crate::{NaturalRef, natural_from_canonical_limbs, common::write_u32};

/// 所有 n 个位置完成且逐字不变量成立后，补末 carry 再形成规范结果。
/// 前件 carry∈{0,1}、used≤n；容量预检已保证数学许可和完整初始化槽。
/// carry1 意味结果至少 32n+1 位，故额外字存在；实际写和前缀仍受检，
/// 失配/结果超 max_bits 为 IIV。写成功才更新 used，无反向扫描。
/// 最终规范工厂独立观察取消，可能在补写后受理；Err 不交付结果视图。
/// 成功后只核准确位长，不尾轮询；零返回空前缀。O(1) 时间/空间，无申请。
/// 返回仅借 output，独占写结束后共享只读；不借输入、容量或 token。
pub(crate) fn finish_add<'out>(output: &'out mut [u32], n: usize, carry: u64, mut used: usize, max_bits: u64, cancel: CancellationToken<'_>) -> Result<NaturalRef<'out>> {
    let has_carry = carry != 0;
    if has_carry {
        let carry_limb = carry as u32;
        let write_view = &mut *output;
        let written = write_u32(write_view, n, carry_limb);
        match written { Ok(()) => (), Err(error) => return Err(error) }
        let after_carry = n + 1;
        used = after_carry;
    }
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
