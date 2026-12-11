//! 双输出只有完整成功才共同交付；输入和输出借用职责分离。
use cosmos_foundation::{CancellationToken,Result};
use crate::{NaturalRef,NaturalCapacity,common::observe,div_rem_capacity::check_div_outputs,div_rem_work::divide_work,div_rem_finish::finish_div_value};

/// 精确返回u=q*d+r与0≤r<d。入口先观察取消，除零内部前件失效为IIV。
/// 所有数学许可及完整初始化容量在写前检查，0/d不清写并返回两个空规范零。
/// Q/R排他且不交活输入；输入可只读别名，返回分别只借Q/R，不借输入/许可/token。
/// 错误不交任何结果，部分输出不具本次数学资格且不能续跑；Q完成后R失败仍整体Err。
/// 单字非零除数的时间为 O(输入字数)，多字非零除数为
/// O((max(U−D+1,0)+1)·ceil((D+1)/32)+输入字数)，U/D 为被除数和除数的位数。
/// 额外 O(1)，工作存储由调用方给出，无申请或共享可写状态。
/// 内部清零、前缀构造、移位、比较和减法每段≤256字/对。
pub fn div_rem_natural<'q,'r>(dividend:&NaturalRef<'_>,divisor:&NaturalRef<'_>,quotient:&'q mut[u32],remainder:&'r mut[u32],quotient_capacity:&NaturalCapacity,remainder_capacity:&NaturalCapacity,cancel:CancellationToken<'_>)->Result<(NaturalRef<'q>,NaturalRef<'r>)> {
    let observed=observe(cancel); match observed {Ok(())=>(),Err(error)=>return Err(error)}
    let q_preflight=&*quotient; let r_preflight=&*remainder;
    let checked=check_div_outputs(dividend,divisor,q_preflight,r_preflight,quotient_capacity,remainder_capacity);
    let validated=match checked {Ok(validated)=>validated,Err(error)=>return Err(error)};
    let (q_max,r_max,q_work,r_work)=validated; let zero=q_work==0; let mut q_used=0; let mut r_used=0;
    if !zero {let work_q=&mut *quotient; let work_option=Some(work_q); let work_r=&mut *remainder;
        let worked=divide_work(dividend,divisor,work_option,work_r,r_work,cancel); let counts=match worked {Ok(counts)=>counts,Err(error)=>return Err(error)};
        q_used=counts.0; r_used=counts.1;
    }
    let q_finish=quotient; let q_constructed=finish_div_value(q_finish,q_work,q_used,q_max,cancel); let q_value=match q_constructed {Ok(q_value)=>q_value,Err(error)=>return Err(error)};
    let r_finish=remainder; let r_constructed=finish_div_value(r_finish,r_work,r_used,r_max,cancel); let r_value=match r_constructed {Ok(r_value)=>r_value,Err(error)=>return Err(error)};
    let assembled=(q_value,r_value); Ok(assembled)
}
