//! dirty工作前缀的真实有界数学清零，不改变Loan初始化长度。
use cosmos_foundation::{CancellationToken,Error,ErrorCode,Result};
use crate::common::{observe,write_u32};

/// 入口先取消，每段至多256次真实写0，成功写后才推进next。
/// work_len≤output.len且next≤work_len，否则IIV；next到work_len才返回true。
/// 调用方独占output；不清许可余尾，不申请/扩容。时间O(min(256,剩余字))、
/// 额外O(1)；Err可留已清前缀但不形成数学值，无共享可写状态或续跑权限。
pub(crate) fn clear_div_step(output:&mut[u32],work_len:usize,next:&mut usize,cancel:CancellationToken<'_>)->Result<bool> {
    let observed=observe(cancel); match observed {Ok(())=>(),Err(error)=>return Err(error)}
    let actual=output.len(); let bad_work=work_len>actual;
    if bad_work {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let start=*next; let bad_start=start>work_len;
    if bad_start {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let remaining=work_len-start; let small=remaining<256;
    let count=if small {remaining}else{256}; let stop=start+count;
    loop {
        let active=*next<stop; if !active {break;}
        let index=*next; let write_view=&mut *output;
        let written=write_u32(write_view,index,0);
        match written {Ok(())=>(),Err(error)=>return Err(error)}
        let new_next=index+1; *next=new_next;
    }
    let finished=*next==work_len; Ok(finished)
}

/// 完整清零工作前缀；每次真实step至多256字并观察取消。
/// 前件work_len≤output.len；错误立即退出，dirty余尾不写。O(work_len)时间、
/// 额外O(1)，输出独占，无申请、共享可写状态、借用逃逸或失败续跑权限。
pub(crate) fn clear_div_work(output:&mut[u32],work_len:usize,cancel:CancellationToken<'_>)->Result<()> {
    let mut next=0;
    loop {let step_output=&mut *output; let next_ref=&mut next; let stepped=clear_div_step(step_output,work_len,next_ref,cancel);
        let finished=match stepped {Ok(finished)=>finished,Err(error)=>return Err(error)}; if finished {return Ok(());}
    }
}
