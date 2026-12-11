//! 初始及最终复制：完整成功一字才推进，每段最多256字。
use cosmos_foundation::{CancellationToken,Error,ErrorCode,Result};
use crate::common::{observe,read_u32,write_u32};

/// 入口先观察取消；next≤input.len且输出足够，否则IIV，不推进失败字。
/// 成功只复制当前至多256字，不写尾部；空复制仍观察取消。
/// 时间O(min(remaining,256))、空间O(1)，无分配或共享写；借用只在调用内。
pub(crate) fn copy_gcd_step(input:&[u32],output:&mut[u32],next:&mut usize,cancel:CancellationToken<'_>)->Result<bool> {
    let observed=observe(cancel); match observed {Ok(())=>(),Err(error)=>return Err(error)}
    let n=input.len(); let actual=output.len(); let bad_output=n>actual; if bad_output {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let start=*next; let bad_start=start>n; if bad_start {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let remaining=n-start; let small=remaining<256; let count=if small {remaining}else{256};
    // count≤n-start，故stop≤n，后续index<n保证index+1不溢出。
    let stop=start+count;
    loop {let active=*next<stop; if !active {break;}
        let index=*next; let read=read_u32(input,index); let word=match read {Ok(word)=>word,Err(error)=>return Err(error)};
        let write_output=&mut *output; let written=write_u32(write_output,index,word); match written {Ok(())=>(),Err(error)=>return Err(error)}
        let new_next=index+1; *next=new_next;
    }
    let finished=*next==n; Ok(finished)
}

/// 将整个规范输入前缀复制，返回准确字数；不清dirty尾，不签发数学值。
/// 每≤256字观察取消，Err不续跑；时间O(n)、空间O(1)，n为输入字数。
/// 输出独占，输入只读；无分配、共享写或逃逸借用。
pub(crate) fn copy_gcd_limbs(input:&[u32],output:&mut[u32],cancel:CancellationToken<'_>)->Result<usize> {
    let n=input.len(); let mut next=0;
    loop {let step_output=&mut *output; let next_ref=&mut next; let stepped=copy_gcd_step(input,step_output,next_ref,cancel);
        let done=match stepped {Ok(done)=>done,Err(error)=>return Err(error)}; if done {return Ok(n);}
    }
}
