//! 以有向半平面核查闭弧角和径向距离。根式只参与符号判断。
use super::{Arena,Point,Scalar,disk::det,stroke_check::radical};
use core::cmp::Ordering::{self,Equal,Greater,Less};
use cosmos_foundation::Result;
use cosmos_intersection::ArcDirection;

pub(super) struct Sector {
    // None 是整周。非空时已归一为逆时针，第二项标识优弧。
    rays:Option<([Point;2],bool)>,
}

impl Sector {
    pub(super) fn full() -> Self { Self { rays:None } }

    /// @pre 两射线来自同一非退化圆上的相异端点，半圆使用两个等价的闭半平面。
    pub(super) fn new(w:&mut Arena<'_, '_>,mut rays:[Point;2],direction:ArcDirection) -> Result<Self> {
        if matches!(direction,ArcDirection::Clockwise) { rays.swap(0,1); }
        let major = det(w,rays[0],rays[1])?.sign(w)?==Less;
        Ok(Self { rays:Some((rays,major)) })
    }

    /// 零向量对应圆心，到任意支撑点等距，允许进入任一角域。
    pub(super) fn contains(&self,w:&mut Arena<'_, '_>,p:Point) -> Result<bool> {
        let Some(([a,b],major)) = self.rays else { return Ok(true); };
        let left = det(w,a,p)?.sign(w)?!=Less;
        let right = det(w,b,p)?.sign(w)?!=Greater;
        Ok(if major { left||right } else { left&&right })
    }

    /// 检查 base+weight√z 的方向。该向量已乘正分母，符号与原向量一致。
    pub(super) fn root(
        &self,w:&mut Arena<'_, '_>,base:Point,weight:Point,z:Scalar,
    ) -> Result<bool> {
        let Some(([a,b],major)) = self.rays else { return Ok(true); };
        let sign = |w:&mut Arena<'_, '_>,ray| {
            let x = det(w,ray,base)?;
            let k = det(w,ray,weight)?;
            radical(w,x,k,z)
        };
        let left = sign(w,a)?!=Less;
        let right = sign(w,b)?!=Greater;
        Ok(if major { left||right } else { left&&right })
    }
}

pub(super) fn scale(w:&mut Arena<'_, '_>,a:Point,k:Scalar) -> Result<Point> {
    Ok([a[0].mul(w,k)?,a[1].mul(w,k)?])
}

/// @brief 比较 |√s−√ρ| 与 d/2。s、ρ 和 d² 在调用前可同乘一个正分母。
/// @pre s≥0，ρ>0。H 非正时须先区分圆心的确切等号，再决定是否平方。
pub(super) fn radial(w:&mut Arena<'_, '_>,s:Scalar,rho:Scalar,d2:Scalar) -> Result<Ordering> {
    let four = Scalar::integer(w,4)?;
    let h = s.add(w,rho)?.mul(w,four)?.sub(w,d2)?;
    if s.sign(w)?==Equal { return h.sign(w); }
    if h.sign(w)?!=Greater { return Ok(Less); }
    let factor = Scalar::integer(w,64)?;
    let rhs = s.mul(w,rho)?.mul(w,factor)?;
    h.square(w)?.compare(w,rhs)
}

/// @brief 圆片法向处 s=k+σ±2√(kσ)。在 H>0 的分支才比较 H²−64ρs。
/// @pre k、σ 都正，且 s>0。s=0 的圆心由调用方单列，避免误判相切为穿入。
/// @post 比较只使用原有标量及 A+B√z 判号，运算失败不能替代几何判断。
pub(super) fn normal(
    w:&mut Arena<'_, '_>,k:Scalar,sigma:Scalar,rho:Scalar,d2:Scalar,positive:bool,
) -> Result<Ordering> {
    let sum = k.add(w,sigma)?;
    let z = k.mul(w,sigma)?;
    let four = Scalar::integer(w,4)?;
    let h = sum.add(w,rho)?.mul(w,four)?.sub(w,d2)?;
    let b = Scalar::integer(w,if positive { 8 } else { -8 })?;
    if radical(w,h,b,z)?!=Greater { return Ok(Less); }
    // H²−64ρs = h²+64(kσ−ρ(k+σ)) ±16(h−8ρ)√(kσ)。
    let factor = Scalar::integer(w,64)?;
    let product = rho.mul(w,sum)?;
    let extra = z.sub(w,product)?.mul(w,factor)?;
    let base = h.square(w)?.add(w,extra)?;
    let eight = Scalar::integer(w,8)?;
    let factor = Scalar::integer(w,if positive { 16 } else { -16 })?;
    let shift = rho.mul(w,eight)?;
    let coefficient = h.sub(w,shift)?.mul(w,factor)?;
    radical(w,base,coefficient,z)
}
