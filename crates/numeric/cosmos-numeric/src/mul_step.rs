//! base-2^32学校乘法的逐cell精化；行尾提交也是独立计费单位。
use cosmos_foundation::{CancellationToken,Error,ErrorCode,Result};
use crate::common::{observe,read_u32,write_u32};

/// 输入非空，output工作前缀已本次清零；row/column/carry由全零初态和成功步归纳。
/// 每段先观察取消，至多256单位；每cell及每行尾各1，未交行尾不能称完成。
/// β=2^32，a,b,d,c<β，ab+d≤β²−β，ab+d+c≤β²−1，左结合u64运算精确。
/// 保持 Y·X_<i+x_i·β^i·Y_<j=O+carry·β^(i+j)。行尾目标此前为零，直接写
/// carry而非再次加；仅最后行缺最高槽且carry0可免访问。位许可保证产品容纳，
/// 非零缺槽carry仍运行拒IIV。索引i+j<work、i+m≤base；进度仅成功写后更新。
/// 单段O(256)、额外O(1)，整体O(nm+n+m)；不申请、无unsafe/别名输出。
/// Err不交数学值，部分输出/进度不能由调用方重包装成已完成结果；无共享写。
pub(crate) fn mul_step(left:&[u32],right:&[u32],output:&mut[u32],work_len:usize,row:&mut usize,column:&mut usize,carry:&mut u64,cancel:CancellationToken<'_>)->Result<bool> {
    let observed=observe(cancel); match observed {Ok(())=>(),Err(error)=>return Err(error)}
    let n=left.len(); let m=right.len(); let actual=output.len();
    let bad_n=n==0; if bad_n {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let bad_m=m==0; if bad_m {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let bad_work=work_len>actual; if bad_work {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let bad_fit=n>work_len; if bad_fit {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let m_minus_one=m-1; let remaining=work_len-n; let bad_pair=m_minus_one>remaining;
    if bad_pair {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let base_len=n+m_minus_one; let extra=work_len-base_len; let bad_extra=extra>1;
    if bad_extra {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let row_start=*row; let column_start=*column; let carry_start=*carry;
    let bad_row=row_start>n; if bad_row {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let bad_column=column_start>m; if bad_column {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let bad_carry=carry_start>=0x1_0000_0000_u64;
    if bad_carry {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let rows_done=row_start==n; let column_nonzero=column_start!=0; let carry_nonzero=carry_start!=0;
    let bad_done=rows_done&&(column_nonzero||carry_nonzero);
    if bad_done {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let mut spent=0_usize;
    loop {
        let within=spent<256; if !within {break;}
        let i=*row; let at_end=i==n; if at_end {break;}
        let j=*column; let cell=j<m;
        if cell {
            let k=i+j;
            let left_read=read_u32(left,i); let a=match left_read {Ok(a)=>a,Err(error)=>return Err(error)};
            let right_read=read_u32(right,j); let b=match right_read {Ok(b)=>b,Err(error)=>return Err(error)};
            let read_view=&*output; let target_read=read_u32(read_view,k);
            let d=match target_read {Ok(d)=>d,Err(error)=>return Err(error)};
            let a64=a as u64; let b64=b as u64; let d64=d as u64; let old_carry=*carry;
            let product=a64*b64; let partial=product+d64; let total=partial+old_carry;
            let low64=total&0xffff_ffff; let low=low64 as u32; let new_carry=total>>32;
            let write_view=&mut *output; let written=write_u32(write_view,k,low);
            match written {Ok(())=>(),Err(error)=>return Err(error)}
            let new_column=j+1; *column=new_column; *carry=new_carry;
        } else {
            let tail=i+m; let tail_present=tail<work_len; let tail_value=*carry as u32;
            if tail_present {
                let tail_view=&mut *output; let tail_written=write_u32(tail_view,tail,tail_value);
                match tail_written {Ok(())=>(),Err(error)=>return Err(error)}
            } else {
                let missing_at_end=tail==work_len; let last_row=n-1; let is_last_row=i==last_row;
                let zero_carry=*carry==0; let valid_missing=missing_at_end&&is_last_row&&zero_carry;
                if !valid_missing {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
            }
            let new_row=i+1; *row=new_row; *column=0; *carry=0;
        }
        let after_unit=spent+1; spent=after_unit;
    }
    let finished=*row==n; Ok(finished)
}
