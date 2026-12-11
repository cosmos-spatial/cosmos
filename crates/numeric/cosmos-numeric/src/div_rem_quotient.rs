//! 商位严格降序提交，首次非零位决定used，后续低位不降低它。
use cosmos_foundation::{Error,ErrorCode,Result};
use crate::common::{read_u32,write_u32};

/// 前件Q已清零、index/offset沿输入位严格降序，调用父刚观察提交取消。
/// 范围/offset/used失配IIV；set=false无写，set=true成功写后首次确定used。
/// 单步O(1)时间/空间，无申请；Q/used独占，无共享可写状态或借用逃逸。
pub(crate) fn write_div_quotient_bit(quotient:&mut[u32],index:usize,offset:u32,set:bool,used:&mut usize)->Result<()> {
    let actual=quotient.len(); let bad_index=index>=actual; let bad_offset=offset>=32; let bad_used=*used>actual;
    if bad_index||bad_offset||bad_used {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    if !set {return Ok(());}
    let read_view=&*quotient; let read=read_u32(read_view,index); let old=match read {Ok(old)=>old,Err(error)=>return Err(error)};
    let mask=1_u32<<offset; let new_word=old|mask; let write_view=&mut *quotient; let written=write_u32(write_view,index,new_word);
    match written {Ok(())=>(),Err(error)=>return Err(error)}
    let first=*used==0; if first {let new_used=index+1; *used=new_used;} Ok(())
}
