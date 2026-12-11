//! 独立左移完成父；多位carry不能套用加法的0/1合同。

use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use crate::{NaturalRef, natural_from_canonical_limbs, common::write_u32};

/// 完整主体递推结束后写可达0x7fffffff的末carry，再签发唯一规范前缀。
/// residual<32、carry<2^residual、used≤body_end；数学容量已保证额外字。
/// 错误前件先IIV，不被迟到取消覆盖；实际写和前缀仍受检。write成功后
/// 才更新used；非零规范源及递推保证最高结果字非零，无反向扫描。
/// 至多额外写1字，然后严格工厂独立观察取消；取消即无结果。零为空前缀，
/// 不擦尾或修改初始化长度。O(1)时间/空间，无申请或共享写；仅借output
/// 返回，不借输入/capacity/token，Err由编排结束owner，不消费半成品。
pub(crate) fn finish_shl<'out>(output: &'out mut [u32], body_end: usize, residual: u32, carry: u64, mut used: usize, max_bits: u64, cancel: CancellationToken<'_>) -> Result<NaturalRef<'out>> {
    let bad_residual = residual >= 32;
    if bad_residual { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    let carry_limit = 1_u64 << residual;
    let bad_carry = carry >= carry_limit;
    if bad_carry { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    let bad_used = used > body_end;
    if bad_used { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    let has_carry = carry != 0;
    if has_carry {
        let carry_limb = carry as u32;
        let write_view = &mut *output;
        let written = write_u32(write_view, body_end, carry_limb);
        match written { Ok(()) => (), Err(error) => return Err(error) }
        let after_carry = body_end + 1;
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
