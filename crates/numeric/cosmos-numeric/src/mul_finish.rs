//! 清零、全部乘加及行尾完成后的唯一规范构造。
use cosmos_foundation::{CancellationToken,Error,ErrorCode,Result};
use crate::{NaturalRef,natural_from_canonical_limbs,common::read_u32};

/// 调用方已证全部工作完成；非零产品至少base_len字，最多裁一最高候选零。
/// 缺额外槽不读取它，不逆扫描；零仅允许base=work=0。关系失配返回IIV。
/// RangeTo借用后经唯一严格工厂，工厂先观察取消；位长超许可为IIV，已确认
/// 错误不被迟到取消覆盖。成功仅借output，不借输入/capacity/token，无尾轮询。
/// O(1)时间/空间，无申请、写入或共享可写状态；Err不交数学值。
pub(crate) fn finish_mul<'out>(output:&'out mut[u32],base_len:usize,work_len:usize,max_bits:u64,cancel:CancellationToken<'_>)->Result<NaturalRef<'out>> {
    let actual=output.len(); let bad_work=work_len>actual;
    if bad_work {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let bad_base=base_len>work_len; if bad_base {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let extra=work_len-base_len; let bad_extra=extra>1;
    if bad_extra {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let is_zero=base_len==0; let bad_zero=is_zero&&work_len!=0;
    if bad_zero {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let final_view:&'out[u32]=output; let mut used=base_len; let has_extra=extra!=0;
    if has_extra {
        let top_read=read_u32(final_view,base_len); let top=match top_read {Ok(top)=>top,Err(error)=>return Err(error)};
        let nonzero=top!=0; if nonzero {used=work_len;}
    }
    let range=..used; let found=final_view.get(range);
    let prefix=match found {Some(prefix)=>prefix,None=>return Err(Error::new(ErrorCode::InternalInvariantViolation))};
    let constructed=natural_from_canonical_limbs(prefix,cancel);
    let natural=match constructed {Ok(natural)=>natural,Err(error)=>return Err(error)};
    let natural_ref=&natural; let bits=natural_ref.bit_len(); let too_wide=bits>max_bits;
    if too_wide {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    Ok(natural)
}
