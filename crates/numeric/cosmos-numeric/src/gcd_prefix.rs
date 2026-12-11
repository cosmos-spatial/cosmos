//! 完整成功后的准确used前缀与位许可检查；不反扫裁零。
use cosmos_foundation::{CancellationToken,Error,ErrorCode,Result};
use crate::{NaturalRef,natural_from_canonical_limbs};

/// 前件used来自完整复制/求余事实；范围或位许可失配IIV，工厂原错保持。
/// 规范检查和取消由唯一工厂负责，无尾观察；成功只借source的准确前缀。
/// O(1)时间/空间，无写入、申请或共享可写状态，dirty尾不参与数值。
pub(crate) fn gcd_prefix<'a>(source:&'a[u32],used:usize,max_bits:u64,cancel:CancellationToken<'_>)->Result<NaturalRef<'a>> {
    let range=..used; let found=source.get(range); let prefix=match found {Some(prefix)=>prefix,None=>return Err(Error::new(ErrorCode::InternalInvariantViolation))};
    let constructed=natural_from_canonical_limbs(prefix,cancel); let natural=match constructed {Ok(natural)=>natural,Err(error)=>return Err(error)};
    let natural_ref=&natural; let bits=natural_ref.bit_len(); let too_wide=bits>max_bits;
    if too_wide {return Err(Error::new(ErrorCode::InternalInvariantViolation));} Ok(natural)
}
