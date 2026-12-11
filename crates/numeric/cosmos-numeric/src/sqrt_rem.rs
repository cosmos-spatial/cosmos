//! 整数平方根与余量共同完成；C scratch不进入返回借用寿命。
use cosmos_foundation::{CancellationToken,Result};
use crate::{NaturalRef,NaturalCapacity,common::observe,sqrt_rem_capacity::check_sqrt_rem_outputs,sqrt_rem_work::sqrt_rem_work,div_rem_finish::finish_div_value};
/// 对规范非负n精确返回n=s²+r、s≥0、0≤r<2s+1；r=0恰为完全平方。
/// 入口先取消，再核三位许可及完整初始化容量；零work均0且不清写，dirty额外尾不读写。
/// S/R/C排他且不交活输入；两个结果分别只借S/R，不借输入、capacity、cancel或C。
/// 只有核心及两个工厂共同成功才返回，工厂本身不证明算术关系；Err不交单结果或续跑。
/// 已受理取消返回Cancelled，位许可/完整容量不足为RepresentationCapacityExceeded；
/// 私有进度或表示不变式失配为InternalInvariantViolation，下层已确认错误保持原样。
/// N位参考O(N²)位工作、O(1)额外控制，调用方给O(N)位工作存储，长段≤256字/对。
/// 无申请、共享可写状态或unsafe；成功后不追加尾取消观察，由所属调用完成父裁决。
pub fn sqrt_rem_natural<'s,'r>(input:&NaturalRef<'_>,root:&'s mut[u32],remainder:&'r mut[u32],threshold:&mut[u32],root_capacity:&NaturalCapacity,remainder_capacity:&NaturalCapacity,threshold_capacity:&NaturalCapacity,cancel:CancellationToken<'_>)->Result<(NaturalRef<'s>,NaturalRef<'r>)> {
    let observed=observe(cancel); match observed {Ok(())=>(),Err(error)=>return Err(error)}
    let s_preflight=&*root; let r_preflight=&*remainder; let c_preflight=&*threshold;
    let checked=check_sqrt_rem_outputs(input,s_preflight,r_preflight,c_preflight,root_capacity,remainder_capacity,threshold_capacity); let validated=match checked {Ok(validated)=>validated,Err(error)=>return Err(error)};
    let (s_limit,r_limit,s_work,r_work,c_work)=validated; let zero=s_work==0; let mut s_used=0; let mut r_used=0;
    if !zero {let work_s=&mut *root; let work_r=&mut *remainder; let work_c=&mut *threshold;
        let worked=sqrt_rem_work(input,work_s,work_r,work_c,s_work,r_work,c_work,cancel); let counts=match worked {Ok(counts)=>counts,Err(error)=>return Err(error)}; s_used=counts.0; r_used=counts.1;
    }
    let s_finish=root; let s_constructed=finish_div_value(s_finish,s_work,s_used,s_limit,cancel); let s_value=match s_constructed {Ok(s_value)=>s_value,Err(error)=>return Err(error)};
    let r_finish=remainder; let r_constructed=finish_div_value(r_finish,r_work,r_used,r_limit,cancel); let r_value=match r_constructed {Ok(r_value)=>r_value,Err(error)=>return Err(error)};
    let assembled=(s_value,r_value); Ok(assembled)
}
