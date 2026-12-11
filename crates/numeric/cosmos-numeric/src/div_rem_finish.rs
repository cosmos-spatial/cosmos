//! 仅在整个核心成功后将一个准确used前缀交唯一规范工厂。
use cosmos_foundation::{CancellationToken,Error,ErrorCode,Result};
use crate::{NaturalRef,natural_from_canonical_limbs};

/// 前件核心完整成功；核used≤work≤len并经工厂构造/取bit_len核max_bits。
/// 关系失配IIV，原错误和工厂取消保持；成功仅借output，无尾轮询。
/// 不扫描裁零、不写尾部或签发任意半成品；O(1)时间/空间，无申请或共享写。
pub(crate) fn finish_div_value<'out>(output:&'out mut[u32],work_len:usize,used:usize,max_bits:u64,cancel:CancellationToken<'_>)->Result<NaturalRef<'out>> {
    let actual=output.len(); let bad_work=work_len>actual; let bad_used=used>work_len;
    if bad_work||bad_used {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let final_view:&'out[u32]=output; let range=..used; let found=final_view.get(range);
    let prefix=match found {Some(prefix)=>prefix,None=>return Err(Error::new(ErrorCode::InternalInvariantViolation))};
    let constructed=natural_from_canonical_limbs(prefix,cancel); let natural=match constructed {Ok(natural)=>natural,Err(error)=>return Err(error)};
    let natural_ref=&natural; let bits=natural_ref.bit_len(); let too_wide=bits>max_bits;
    if too_wide {return Err(Error::new(ErrorCode::InternalInvariantViolation));} Ok(natural)
}
