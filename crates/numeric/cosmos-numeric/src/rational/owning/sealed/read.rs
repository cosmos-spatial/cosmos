//! 已检查不可变拥有值的受控重借与有限共享。
use cosmos_foundation::{CancellationToken,Error,ErrorCode,Result};
use crate::{RationalRef,natural_from_canonical_limbs,integer_from_parts,common::observe};
use super::Rational;
impl Rational {
    /// 先取消，核真实长度/capacity及两范围，再通过真实工厂形成规范重借。
    /// 数值资格来自私有不可变owner；不重复gcd，返回只借本句柄，不借token。
    /// O(1)时间/空间，无申请/写入，多个共享读取可并发且受实际handle借用约束。
    pub fn as_ref<'s>(&'s self,cancel:CancellationToken<'_>)->Result<RationalRef<'s,'s>> {
        let r=observe(cancel); let ()=match r {Ok(m)=>m,Err(e)=>return Err(e)};
        let owner_ref=&self.owner; let actual=owner_ref.as_slice(); let len=actual.len();
        let owner_ref=&self.owner; let capacity=owner_ref.capacity();
        let n=self.numerator_used; let d=self.denominator_used; let bad_n=n>len;
        if bad_n {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
        let tail=len-n; let bad_d=tail!=d; let bad_capacity=capacity!=len; let empty=d==0;
        if bad_d||bad_capacity||empty {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
        let r=actual.split_at_checked(n); let parts=match r {Some(m)=>m,None=>return Err(Error::new(ErrorCode::InternalInvariantViolation))};
        let (ns,ds)=parts;
        let r=natural_from_canonical_limbs(ns,cancel); let numerator=match r {Ok(m)=>m,Err(e)=>return Err(e)};
        let r=natural_from_canonical_limbs(ds,cancel); let denominator=match r {Ok(m)=>m,Err(e)=>return Err(e)};
        let sign=self.sign; let r=integer_from_parts(sign,numerator,cancel); let integer=match r {Ok(m)=>m,Err(e)=>return Err(e)};
        let value=RationalRef {numerator:integer,denominator}; Ok(value)
    }
    /// 显式增持真实SharedBuffer的有限引用计数，失败保持原句柄，无载荷/control复制。
    /// O(1)空间，竞争CAS重试次数无固定上界；成员决定适用Send/Sync，无手写unsafe。
    pub fn try_clone(&self)->Result<Self> {
        let owner_ref=&self.owner; let r=owner_ref.try_clone(); let owner=match r {Ok(m)=>m,Err(e)=>return Err(e)};
        let sign=self.sign; let numerator_used=self.numerator_used; let denominator_used=self.denominator_used;
        let value=Self {owner,sign,numerator_used,denominator_used}; Ok(value)
    }
}
