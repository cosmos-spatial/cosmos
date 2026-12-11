//! 只用严格分离的定点有理外包过滤比较。区间不会进入封存载荷。
mod arithmetic;

use self::arithmetic::Interval;
use cosmos_foundation::Result;
use cosmos_intersection::{RationalInputLimbs,algebraic_pair::AlgebraicCoordinateFormula};
use cosmos_numeric::{IntegerSign,RadicalWorkspace,RationalRef};
use core::cmp::Ordering;
use super::ValueRef;

pub(super) fn from_frozen(value:ValueRef<'_>)->Result<Bounds> {
    let mut roots=[Interval::ONE;4];
    for (axis,root) in roots.iter_mut().take(value.root_count()).enumerate() {
        let Some(r)=Interval::rational(value.root(axis)?).and_then(Interval::sqrt)
            else {return Ok(Bounds::UNKNOWN);};
        *root=r;
    }
    let mut rows=[Interval::ZERO;4];
    for (part,row) in rows.iter_mut().enumerate() {
        for mask in 0..(1<<value.root_count()) {
            let c=value.coefficient(part,mask)?;
            if matches!(c.sign,IntegerSign::Zero) {continue;}
            let Some(sum)=term(c,mask,&roots).and_then(|v|row.add(v))
                else {return Ok(Bounds::UNKNOWN);};
            *row=sum;
        }
    }
    Ok(finish(rows))
}

/// 分母固定为 2^24。区间无法用两个 i64 保存时只关闭过滤。
#[derive(Clone,Copy)]
pub(super) struct Bounds(i64,i64);

impl Bounds {
    pub(super) const UNKNOWN:Self=Self(1,0);

    pub(in crate::algebraic::general) fn scaled(self) -> Option<[i64; 2]> {
        (self.0 <= self.1).then_some([self.0, self.1])
    }

    pub(super) fn separates(self,other:Self)->Option<Ordering> {
        if self.0>self.1 || other.0>other.1 {return None;}
        if self.1<other.0 {return Some(Ordering::Less);}
        if other.1<self.0 {return Some(Ordering::Greater);}
        None
    }

    fn compact(x:Option<Interval>)->Self {
        let Some(Interval(lower,upper))=x else {return Self::UNKNOWN;};
        match (i64::try_from(lower),i64::try_from(upper)) {
            (Ok(a),Ok(b))=>Self(a,b),
            _=>Self::UNKNOWN,
        }
    }
}

pub(super) fn rational(x:RationalInputLimbs<'_>)->Bounds {
    Bounds::compact(Interval::rational(x))
}

pub(super) fn quadratic(root:RationalInputLimbs<'_>,[a,b]:[RationalInputLimbs<'_>;2])->Bounds {
    Bounds::compact((||{
        let root=Interval::rational(root)?.sqrt()?;
        Interval::rational(a)?.add(Interval::rational(b)?.mul(root)?)
    })())
}

/// @brief 从实际保存的规范系数构造含真值的闭区间，非空分支按正平方根解释。
/// @post 任一中间界超宽或分母外包含零就关闭过滤。成功候选以不交叠的闭区间作严格比较。
/// @complexity 固定至多十六个系数位置。超出四字的幅值先拒绝过滤，不增加变量长缓冲。
pub(super) fn evaluate(
    basis:&[&RationalRef<'_, '_>],w:&RadicalWorkspace<'_, '_,'_>,value:AlgebraicCoordinateFormula,used:usize,
) -> Result<Bounds> {
    let mut roots=[Interval::ONE;4];
    for (i,&root) in basis.iter().enumerate() {
        if used&(1<<i)==0 {continue;}
        let Some(root)=Interval::rational(parts(root)).and_then(Interval::sqrt) else {return Ok(Bounds::UNKNOWN);};
        roots[i]=root;
    }
    let part=value.numerator;
    let mut result=[Interval::ZERO;4];
    for (out,row) in result.iter_mut().zip([part.constant,part.weight,part.radicand,value.denominator]) {
        for mask in 0..1<<basis.len() {
            if mask&!used!=0 {continue;}
            let c=w.coefficient(row,mask)?;
            if matches!(c.numerator().sign(),IntegerSign::Zero) {continue;}
            let Some(term)=term(parts(&c),mask,&roots) else {return Ok(Bounds::UNKNOWN);};
            let Some(sum)=out.add(term) else {return Ok(Bounds::UNKNOWN);};
            *out=sum;
        }
    }
    Ok(finish(result))
}

fn finish([a,b,d,q]:[Interval;4])->Bounds {
    Bounds::compact(if b==Interval::ZERO {
        a.div(q)
    } else {
        d.sqrt().and_then(|s|b.mul(s)).and_then(|x|a.add(x)).and_then(|x|x.div(q))
    })
}

fn term(c:RationalInputLimbs<'_>,mask:usize,roots:&[Interval;4])->Option<Interval> {
    let mut value=Interval::rational(c)?;
    for (i,&root) in roots.iter().enumerate() {
        if mask&(1<<i)!=0 {value=value.mul(root)?;}
    }
    Some(value)
}

fn parts<'a>(r:&'a RationalRef<'_, '_>)->RationalInputLimbs<'a> {
    RationalInputLimbs {
        sign:r.numerator().sign(),numerator:r.numerator().magnitude().limbs(),denominator:r.denominator().limbs(),
    }
}
