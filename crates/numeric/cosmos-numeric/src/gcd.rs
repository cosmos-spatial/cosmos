//! 只借独立G的非负gcd入口；初始化、工作区和最终完成职责明确。
use cosmos_foundation::{CancellationToken,Result};
use crate::{NaturalRef,NaturalCapacity,common::observe,gcd_capacity::check_gcd_outputs,gcd_copy::copy_gcd_limbs,gcd_work::gcd_work,gcd_prefix::gcd_prefix};

/// 精确返回非负gcd，含gcd(0,0)=0；输入规范且可只读别名，不初排序。
/// G为K位，三scratch均K+1位，四片完整初始化且互斥；先核许可/完整长度。
/// 任一失败不交付数学值，私有半成品不支持续跑；成功只借G，原输入、
/// scratch、容量和token均不成为返回值依赖。dirty尾不参加数值。
/// 保守时间O(K³)、工作区O(K)位、额外控制O(1)，K为最大输入位数。
/// 初/终复制每≤256字、每轮及求余内部观察取消，无分配或共享可写状态。
pub fn gcd_natural<'out>(left:&NaturalRef<'_>,right:&NaturalRef<'_>,output:&'out mut[u32],x:&mut[u32],y:&mut[u32],r:&mut[u32],output_capacity:&NaturalCapacity,scratch_capacity:&NaturalCapacity,cancel:CancellationToken<'_>)->Result<NaturalRef<'out>> {
    let observed=observe(cancel); match observed {Ok(())=>(),Err(error)=>return Err(error)}
    let g_preflight:&[u32]=output; let x_preflight:&[u32]=x; let y_preflight:&[u32]=y; let r_preflight:&[u32]=r;
    let checked=check_gcd_outputs(left,right,g_preflight,x_preflight,y_preflight,r_preflight,output_capacity,scratch_capacity);
    let validated=match checked {Ok(validated)=>validated,Err(error)=>return Err(error)}; let (value_bits,output_max_bits)=validated;
    let left_limbs=left.limbs(); let right_limbs=right.limbs();
    let x_copy=&mut *x; let copied_x=copy_gcd_limbs(left_limbs,x_copy,cancel); let x_used=match copied_x {Ok(x_used)=>x_used,Err(error)=>return Err(error)};
    let y_copy=&mut *y; let copied_y=copy_gcd_limbs(right_limbs,y_copy,cancel); let y_used=match copied_y {Ok(y_used)=>y_used,Err(error)=>return Err(error)};
    let g_copied={
        let work_x=&mut *x; let work_y=&mut *y; let work_r=&mut *r;
        let worked=gcd_work(work_x,work_y,work_r,x_used,y_used,value_bits,scratch_capacity,cancel);
        let gcd_value=match worked {Ok(gcd_value)=>gcd_value,Err(error)=>return Err(error)}; let gcd_ref=&gcd_value; let final_limbs=gcd_ref.limbs();
        let final_copy=&mut *output; copy_gcd_limbs(final_limbs,final_copy,cancel)
    };
    let g_used=match g_copied {Ok(g_used)=>g_used,Err(error)=>return Err(error)};
    let final_view:&'out[u32]=output; let completed=gcd_prefix(final_view,g_used,output_max_bits,cancel); completed
}
