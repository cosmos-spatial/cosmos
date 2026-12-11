//! Euclid 工作循环，宽操作数轮转，短尾在定宽整数中完成。
use cosmos_foundation::{CancellationToken,Result};
use crate::{NaturalRef,NaturalCapacity,common::observe,gcd_prefix::gcd_prefix,gcd_remainder::gcd_remainder,gcd_short::gcd_short};

/// 前件X/Y规范used≤片长且值≤value_bits；三片互斥、完整初始化并有K+1许可。
/// 保持gcd(X,Y)=原gcd，成功余数0≤r<Y；不排序，单零/零零按gcd(X,0)=X停止。
/// 通用轮短借用全部结束后才轮转；双方至多四字时在 X 槽写最终规范前缀。
/// Err 不轮转或续跑。返回只借最后 X 工作槽，
/// 仅供公开父最终复制。保守时间O(K³)、工作区O(K)位，额外控制O(1)。
/// 每轮及长求余内部观察取消；无分配、共享写或机器计数2K+2物化。
pub(crate) fn gcd_work<'work>(mut x:&'work mut[u32],mut y:&'work mut[u32],mut r:&'work mut[u32],mut x_used:usize,mut y_used:usize,value_bits:u64,scratch_capacity:&NaturalCapacity,cancel:CancellationToken<'_>)->Result<NaturalRef<'work>> {
    loop {
        let observed=observe(cancel); match observed {Ok(())=>(),Err(error)=>return Err(error)}
        let done=y_used==0;
        if done {break;}
        if x_used <= 4 && y_used <= 4 {
            x_used = gcd_short(x, y, x_used, y_used, cancel)?;
            break;
        }
        let remainder_result={
            let x_view:&[u32]=x; let y_view:&[u32]=y;
            let x_constructed=gcd_prefix(x_view,x_used,value_bits,cancel); let x_value=match x_constructed {Ok(x_value)=>x_value,Err(error)=>return Err(error)}; let x_ref=&x_value;
            let y_constructed=gcd_prefix(y_view,y_used,value_bits,cancel); let y_value=match y_constructed {Ok(y_value)=>y_value,Err(error)=>return Err(error)}; let y_ref=&y_value;
            let remainder_output=&mut *r; let computed=gcd_remainder(x_ref,y_ref,remainder_output,scratch_capacity,cancel); computed
        };
        let new_used=match remainder_result {Ok(new_used)=>new_used,Err(error)=>return Err(error)};
        // 三个完整fat reference携带各自真实容量；不在旧视图存活时转移。
        let old_x=x; x=y; y=r; r=old_x; x_used=y_used; y_used=new_used;
    }
    let final_view: &'work [u32] = x;
    gcd_prefix(final_view, x_used, value_bits, cancel)
}
