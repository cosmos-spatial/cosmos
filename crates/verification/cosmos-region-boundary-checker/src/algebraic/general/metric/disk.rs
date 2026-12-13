//! 圆盘与一条已核闭单调片。仅返回距离和半径的精确序，不保留足点。
use super::{Arena,Edge,Point,Scalar,candidate::{dot,projection},feature::{self,Carrier}};
use super::super::{generate::Fragments,geometry::{self,Geometry},numbers::Value};
use crate::{Disk,error::rejected};
use core::cmp::Ordering::{self,Greater,Less};
use cosmos_foundation::{CancellationToken,Result};
use cosmos_intersection::ArcDirection;
use cosmos_runtime::ResourceLedger;

pub(in crate::algebraic::general) struct DiskTest<'l,'c> {
    w:Arena<'l,'c>,
    base:[usize;2],
}

impl<'l,'c> DiskTest<'l,'c> {
    pub(in crate::algebraic::general) fn new(
        ledger:&'l ResourceLedger, cancel:CancellationToken<'c>,
    ) -> Result<Self> {
        let w = Arena::new(ledger,cancel)?;
        let base = w.mark();
        Ok(Self { w,base })
    }

    /// 每个候选从相同的常量槽开始。片端点、原载体和方向均来自已核单调细分。
    fn read(
        &mut self, g:&Geometry<'_, '_>, f:&Fragments<'_>, i:usize, d:Disk,
    ) -> Result<(Point,Edge,Scalar)> {
        let w = &mut self.w;
        w.trim(self.base);
        let edge = read_edge(w,g,f,i)?;
        let p = [Scalar::integer(w,i128::from(d.center.x()))?,Scalar::integer(w,i128::from(d.center.y()))?];
        let diameter = i128::from(d.diameter_nm);
        Ok((p,edge,Scalar::integer(w,diameter*diameter)?))
    }

    /// @brief 构造到无限载体的最近点，只有点在闭片上时才采用它。
    /// @pre 盘为正直径，i 指向已核片。圆心重合时任一端点都实现最小值。
    /// @post 比较四倍最小平方距与直径平方。失败时无外借暂存。
    /// @complexity 每候选常数次精确运算，位长另计。每次查询独占此对象。
    pub(in crate::algebraic::general) fn project(
        &mut self, g:&Geometry<'_, '_>, f:&Fragments<'_>, i:usize, d:Disk,
    ) -> Result<Ordering> {
        let (lhs,d2) = self.projected(g,f,i,d)?;
        lhs.compare(&mut self.w,d2)
    }

    fn projected(
        &mut self, g:&Geometry<'_, '_>, f:&Fragments<'_>, i:usize, d:Disk,
    ) -> Result<(Scalar,Scalar)> {
        let (p,edge,d2) = self.read(g,f,i,d)?;
        let w = &mut self.w;
        let foot = match edge.carrier {
            Carrier::Line(line) => Some(projection::perpendicular(w,p,line)?),
            Carrier::Circle { center,squared_radius,.. } => projection::radial(w,p,center,squared_radius)?,
        };
        let closest = if let Some((q,squared)) = foot && edge.contains(w,q)? {
            squared
        } else {
            let [a,b] = edge.ends;
            let x = feature::distance(w,p,a)?;
            let y = feature::distance(w,p,b)?;
            if x.compare(w,y)?==Greater { y } else { x }
        };
        let four = Scalar::integer(w,4)?;
        Ok((closest.mul(w,four)?,d2))
    }

    /// @brief 只构造一次真实最短平方距。首项为相对原盘的序，次项按间距递增。
    /// @pre 正直径。确值 m 编为 2m，(m,m+1) 编为 2m+1，严格超限编为 2L+1。
    /// @post 每次二分只改变比较阈值，绝不改变圆心、半径或几何真值。
    /// @complexity 比较上限之后至多 32 次二分。每次回收阈值表达式，算术失败不回退。
    pub(in crate::algebraic::general) fn gap(
        &mut self, g:&Geometry<'_, '_>, f:&Fragments<'_>, i:usize, d:Disk, limit:u32,
    ) -> Result<(Ordering,u64)> {
        let (lhs,d2) = self.projected(g,f,i,d)?;
        let w = &mut self.w;
        let cmp = lhs.compare(w,d2)?;
        gap_rank(w,lhs,cmp,d.diameter_nm,limit)
    }

    /// @brief 以端点导数或短弧开角判断内点极小，独立核对同一精确距离序。
    /// @pre 已核闭象限弧，非零直段，正直径。等于端点时走端点分支。
    /// @post 不求投影或新根。相等保留相切，算术及取消失败原样传播。
    /// @complexity 每对常数次精确运算。工作区不跨候选保留表达式。
    pub(in crate::algebraic::general) fn check(
        &mut self, g:&Geometry<'_, '_>, f:&Fragments<'_>, i:usize, d:Disk,
    ) -> Result<Ordering> {
        self.check_at(g,f,i,d,0)
    }

    /// 直接比较端点、直段或弧极小值与扩大 m 的半径。以原平方和增量核阈值。
    pub(in crate::algebraic::general) fn check_at(
        &mut self, g:&Geometry<'_, '_>, f:&Fragments<'_>, i:usize, d:Disk, m:u32,
    ) -> Result<Ordering> {
        let (p,edge,original) = self.read(g,f,i,d)?;
        let w = &mut self.w;
        let d2 = if m==0 { original } else {
            let n = i128::from(m);
            let delta = Scalar::integer(w,4*n*(i128::from(d.diameter_nm)+n))?;
            original.add(w,delta)?
        };
        let [mut a,mut b] = edge.ends;
        let four = Scalar::integer(w,4)?;
        match edge.carrier {
            Carrier::Line(_) => {
                let v = feature::difference(w,b,a)?;
                let u = feature::difference(w,p,a)?;
                let t = feature::difference(w,p,b)?;
                if dot(w,u,v)?.sign(w)?==Greater && dot(w,t,v)?.sign(w)?==Less {
                    let lhs = det(w,v,u)?.square(w)?.mul(w,four)?;
                    let length = dot(w,v,v)?;
                    let rhs = d2.mul(w,length)?;
                    return lhs.compare(w,rhs);
                }
            }
            Carrier::Circle { center:c,squared_radius:rho,direction } => {
                if matches!(direction,ArcDirection::Clockwise) { core::mem::swap(&mut a,&mut b); }
                let u = feature::difference(w,a,c)?;
                let v = feature::difference(w,b,c)?;
                let t = feature::difference(w,p,c)?;
                if det(w,u,t)?.sign(w)?==Greater && det(w,v,t)?.sign(w)?==Less {
                    let s = dot(w,t,t)?;
                    // 只在 H 为正时平方。开角命中保证 sρ>0，因此 H=0 也严格侵入。
                    let h = s.add(w,rho)?.mul(w,four)?.sub(w,d2)?;
                    if h.sign(w)?!=Greater { return Ok(Less); }
                    let factor = Scalar::integer(w,64)?;
                    let rhs = s.mul(w,rho)?.mul(w,factor)?;
                    return h.square(w)?.compare(w,rhs);
                }
            }
        }
        let endpoint = |w:&mut Arena<'_, '_>,q| {
            let delta = feature::difference(w,q,p)?;
            dot(w,delta,delta)?.mul(w,four)?.compare(w,d2)
        };
        Ok(endpoint(w,a)?.min(endpoint(w,b)?))
    }
}

/// 共用四倍最小平方距和原直径的比较序。只对候选一次求距，二分只调整阈值。
pub(super) fn gap_rank(
    w:&mut Arena<'_, '_>, lhs:Scalar, cmp:Ordering, diameter_nm:u32, limit:u32,
) -> Result<(Ordering,u64)> {
    if cmp!=Greater { return Ok((cmp,0)); }
    let base = w.mark();
    let mut at = |m:u32| {
        crate::error::observe(w.cancel)?;
        w.trim(base);
        // D+2m < 2^34，提升后平方，不把扩大的阈值存回原直径。
        let diameter = i128::from(diameter_nm)+2*i128::from(m);
        let threshold = Scalar::integer(w,diameter*diameter)?;
        lhs.compare(w,threshold)
    };
    let end = 2*u64::from(limit);
    match at(limit)? {
        Greater => return Ok((cmp,end+1)),
        Ordering::Equal => return Ok((cmp,end)),
        Less => {}
    }
    // 已知距离严格位于 (lo,hi)，只有遇到等号才提前退出。
    let (mut lo,mut hi) = (0u32,limit);
    while hi-lo>1 {
        let mid = lo+(hi-lo)/2;
        match at(mid)? {
            Less => hi = mid,
            Greater => lo = mid,
            Ordering::Equal => return Ok((cmp,2*u64::from(mid))),
        }
    }
    Ok((cmp,2*u64::from(lo)+1))
}

/// 已核真实片的标量解码，不推导极值或命中关系。
pub(super) fn read_edge(
    w:&mut Arena<'_, '_>, g:&Geometry<'_, '_>, f:&Fragments<'_>, i:usize,
) -> Result<Edge> {
    let part = f.pieces.as_slice().get(i).ok_or_else(rejected)?;
    let carrier = *f.carriers.as_slice().get(part.carrier).ok_or_else(rejected)?;
    let value = |w:&mut Arena<'_, '_>,v:Value| Scalar::import(w,g.numbers.get(v)?);
    let point = |w:&mut Arena<'_, '_>,[x,y]:geometry::Point| -> Result<Point> {
        Ok([value(w,x)?,value(w,y)?])
    };
    let [a,b] = part.endpoints;
    let ends = [point(w,a)?,point(w,b)?];
    let carrier = match (carrier,part.arc) {
        (geometry::Carrier::Line([a,b,c]),None) => Carrier::Line([value(w,a)?,value(w,b)?,value(w,c)?]),
        (geometry::Carrier::Circle { center,rho,.. },Some(direction)) => Carrier::Circle {
            center:point(w,center)?, squared_radius:value(w,rho)?, direction,
        },
        _ => return Err(rejected()),
    };
    Ok(Edge { carrier,ends })
}

pub(super) fn det(w:&mut Arena<'_, '_>,a:Point,b:Point) -> Result<Scalar> {
    let x = a[0].mul(w,b[1])?;
    let y = a[1].mul(w,b[0])?;
    x.sub(w,y)
}
