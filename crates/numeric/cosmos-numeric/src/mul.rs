//! 已初始化独占输出上的精确自然数乘法编排。
use cosmos_foundation::{CancellationToken,Error,ErrorCode,Result};
use crate::{NaturalRef,NaturalCapacity,common::observe,mul_capacity::check_mul_output,
    mul_clear::clear_mul_step,mul_step::mul_step,mul_finish::finish_mul};

/// 精确计算两规范自然数的积；两输入可相同，output与活输入排他且完整初始化。
/// 入口取消→唯一位许可/完整容量→实际工作前缀清零→逐cell/独立行尾→严格工厂。
/// 零完整预检后O(1)返回空前缀、不清尾；非零O(nm+n+m)，n/m为输入字数，
/// 额外O(1)，不申请/扩容/unsafe。许可余尾保持，完整owner退账由外层负责。
/// 每段最多256计费单位，非固定时延承诺。Err不交数学值；调用者结束失败路径，
/// 不消费或重新包装半成品。结果只借output，无共享可写状态或公开续跑权限。
pub fn mul_natural<'out>(left:&NaturalRef<'_>,right:&NaturalRef<'_>,output:&'out mut[u32],capacity:&NaturalCapacity,cancel:CancellationToken<'_>)->Result<NaturalRef<'out>> {
    let observed=observe(cancel); match observed {Ok(())=>(),Err(error)=>return Err(error)}
    let preflight_view=&*output; let checked=check_mul_output(left,right,preflight_view,capacity);
    let validated=match checked {Ok(validated)=>validated,Err(error)=>return Err(error)};
    let (max_bits,base_len,work_len)=validated;
    let left_limbs=left.limbs(); let right_limbs=right.limbs(); let n=left_limbs.len();
    let is_zero=base_len==0; let mut clear_next=0_usize; let mut row=0_usize;
    let mut column=0_usize; let mut carry=0_u64;
    if !is_zero {
        loop {
            let clear_output=&mut *output; let clear_next_ref=&mut clear_next;
            let cleared=clear_mul_step(clear_output,work_len,clear_next_ref,cancel);
            let clear_finished=match cleared {Ok(clear_finished)=>clear_finished,Err(error)=>return Err(error)};
            if clear_finished {break;}
        }
        loop {
            let step_output=&mut *output; let row_ref=&mut row; let column_ref=&mut column; let carry_ref=&mut carry;
            let stepped=mul_step(left_limbs,right_limbs,step_output,work_len,row_ref,column_ref,carry_ref,cancel);
            let step_finished=match stepped {Ok(step_finished)=>step_finished,Err(error)=>return Err(error)};
            if step_finished {break;}
        }
        let clear_done=clear_next==work_len; let rows_done=row==n; let column_done=column==0; let carry_done=carry==0;
        let complete=clear_done&&rows_done&&column_done&&carry_done;
        if !complete {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    }
    let finish_output=output; let completed=finish_mul(finish_output,base_len,work_len,max_bits,cancel);
    let natural=match completed {Ok(natural)=>natural,Err(error)=>return Err(error)}; Ok(natural)
}
