//! 独立检查开圆端与闭带对一条真实闭片的距离序。全程不构造最近点对。
use super::{Arena,Edge,Point,Scalar,candidate::dot,disk::{DiskTest,det,read_edge},feature::{Carrier,difference}};
use super::super::{generate::Fragments,geometry::Geometry};
use crate::Disk;
use core::cmp::Ordering::{self,Equal,Greater,Less};
use cosmos_foundation::{CancellationToken,Result};
use cosmos_intersection::ArcDirection;
use cosmos_region_boundary::round_segment_clearance::RoundSegment;
use cosmos_runtime::ResourceLedger;

pub(in crate::algebraic::general) struct StrokeCheck<'l,'c> {
    pub(super) cap:DiskTest<'l,'c>,
    pub(super) w:Arena<'l,'c>,
    pub(super) base:[usize;2],
}

impl<'l,'c> StrokeCheck<'l,'c> {
    pub(in crate::algebraic::general) fn new(
        ledger:&'l ResourceLedger, cancel:CancellationToken<'c>,
    ) -> Result<Self> {
        let w = Arena::new(ledger,cancel)?;
        let base = w.mark();
        Ok(Self { cap:DiskTest::new(ledger,cancel)?,w,base })
    }

    /// @brief 先查两端盘，未严格侵入时再查中部闭带。
    /// @pre 正径，闭片在真实载体上。弧按已核闭象限切分。
    /// @post 进入开内部返回 Less，单纯触及返回 Equal。两端重合只检查一个闭盘。
    /// @complexity 每对常数次精确算术，按位长计量。临时表达式只在本次判别中有效。
    pub(in crate::algebraic::general) fn check(
        &mut self, g:&Geometry<'_, '_>, f:&Fragments<'_>, i:usize, s:RoundSegment,
    ) -> Result<Ordering> {
        self.check_at(g,f,i,s,0)
    }

    /// 两端盘按半径增加 m，中间闭带按直径增加 2m。提升后再计算，避免 u32 溢出。
    pub(in crate::algebraic::general) fn check_at(
        &mut self, g:&Geometry<'_, '_>, f:&Fragments<'_>, i:usize, s:RoundSegment, m:u32,
    ) -> Result<Ordering> {
        let [a,b] = s.center;
        let diameter_nm = s.diameter_nm;
        let first = self.cap.check_at(g,f,i,Disk { center:a,diameter_nm },m)?;
        if first==Less || a==b { return Ok(first); }
        let second = self.cap.check_at(g,f,i,Disk { center:b,diameter_nm },m)?;
        if second==Less { return Ok(Less); }
        let w = &mut self.w;
        w.trim(self.base);
        let edge = read_edge(w,g,f,i)?;
        let point = |w:&mut Arena<'_, '_>,p:cosmos_pointset_checker::Point| -> Result<Point> {
            Ok([Scalar::integer(w,i128::from(p.x()))?,Scalar::integer(w,i128::from(p.y()))?])
        };
        let ends = [point(w,a)?,point(w,b)?];
        let band = Band::new(w,ends,i128::from(diameter_nm)+2*i128::from(m))?;
        Ok(first.min(second).min(band.compare(w,edge)?))
    }
}

struct Band {
    ends:[Point;2],
    v:Point,
    length2:Scalar,
    four:Scalar,
    bound:Scalar,
}

impl Band {
    fn new(w:&mut Arena<'_, '_>,ends:[Point;2],diameter:i128) -> Result<Self> {
        let v = difference(w,ends[1],ends[0])?;
        let length2 = dot(w,v,v)?;
        let d = Scalar::integer(w,diameter)?;
        let bound = d.square(w)?.mul(w,length2)?;
        Ok(Self { ends,v,length2,four:Scalar::integer(w,4)?,bound })
    }

    /// 在纵向参数 0 到 |v|² 之间比较到中心线的法向距离。
    /// 两条截断线上的距离就是相应端盘半径方向的距离，已由端盘分支检查。
    fn compare(&self,w:&mut Arena<'_, '_>,edge:Edge) -> Result<Ordering> {
        let [a,b] = self.ends;
        let mut best = Greater;
        let mut sides = [Equal;2];
        for (i,p) in edge.ends.into_iter().enumerate() {
            let u = difference(w,p,a)?;
            let h = det(w,self.v,u)?;
            sides[i] = h.sign(w)?;
            let t = dot(w,self.v,u)?;
            if t.sign(w)?!=Less && t.compare(w,self.length2)?!=Greater {
                let scaled = h.square(w)?.mul(w,self.four)?;
                best = best.min(scaled.compare(w,self.bound)?);
            }
        }
        if best==Less { return Ok(Less); }
        let [mut x,mut y] = edge.ends;
        match edge.carrier {
            Carrier::Line(_) => {
                // 非常量的仿射横距只有穿过零时产生内点极小。端点接触已由端盘或片端覆盖。
                if sides[0]!=Equal && sides[0]==sides[1].reverse() {
                    let v = difference(w,y,x)?;
                    let left = difference(w,a,x)?;
                    let right = difference(w,b,x)?;
                    let u = det(w,v,left)?.sign(w)?;
                    if u!=Equal && u==det(w,v,right)?.sign(w)?.reverse() { return Ok(Less); }
                }
            }
            Carrier::Circle { center,squared_radius,direction } => {
                if matches!(direction,ArcDirection::Clockwise) { core::mem::swap(&mut x,&mut y); }
                let rays = [difference(w,x,center)?,difference(w,y,center)?];
                best = best.min(self.arc(w,center,squared_radius,rays)?);
            }
        }
        Ok(best)
    }

    /// 闭角内的中心线交点和两条法向是剩余的全部极小值候选。
    fn arc(&self,w:&mut Arena<'_, '_>,center:Point,rho:Scalar,[u,v]:[Point;2]) -> Result<Ordering> {
        let axis = self.v;
        let normal = [axis[1].neg(w)?,axis[0]];
        let offset = difference(w,center,self.ends[0])?;
        let b = dot(w,axis,offset)?;
        let h = det(w,axis,offset)?;
        let rr = rho.mul(w,self.length2)?;
        let hh = h.square(w)?;
        let delta = rr.sub(w,hh)?;
        if delta.sign(w)?!=Less {
            let t_end = b.sub(w,self.length2)?;
            let m = h.neg(w)?;
            // l(X−C) = −h n ± v √Δ，正比例缩放不改变闭角归属。
            for sign in [Scalar::ONE,Scalar::ONE.neg(w)?] {
                if radical(w,b,sign,delta)?==Less || radical(w,t_end,sign,delta)?==Greater { continue; }
                let endpoint = |w:&mut Arena<'_, '_>,r| {
                    let base = det(w,r,normal)?.mul(w,m)?;
                    let weight = det(w,r,axis)?.mul(w,sign)?;
                    radical(w,base,weight,delta)
                };
                if endpoint(w,u)?!=Less && endpoint(w,v)?!=Greater { return Ok(Less); }
            }
        }
        if b.sign(w)?==Less || b.compare(w,self.length2)?==Greater { return Ok(Greater); }
        // 驻点径向为 ±n，投影参数都为 b。比较 4(h±√(ρl))² 与 D²l。
        let base = hh.add(w,rr)?.mul(w,self.four)?.sub(w,self.bound)?;
        let eight = Scalar::integer(w,8)?;
        let weight = h.mul(w,eight)?;
        let mut best = Greater;
        for (dir,k) in [(normal,weight),([normal[0].neg(w)?,normal[1].neg(w)?],weight.neg(w)?)] {
            if det(w,u,dir)?.sign(w)?!=Less && det(w,v,dir)?.sign(w)?!=Greater {
                best = best.min(radical(w,base,k,rr)?);
            }
        }
        Ok(best)
    }
}

/// s 非负。判 a+c√s 的符号，只对严格异号的两项比较平方。
pub(super) fn radical(w:&mut Arena<'_, '_>,a:Scalar,c:Scalar,s:Scalar) -> Result<Ordering> {
    let x = a.sign(w)?;
    let y = c.sign(w)?;
    if y==Equal || s.sign(w)?==Equal { return Ok(x); }
    if x==Equal || x==y { return Ok(y); }
    let lhs = a.square(w)?;
    let rhs = c.square(w)?.mul(w,s)?;
    let cmp = lhs.compare(w,rhs)?;
    Ok(if x==Greater { cmp } else { cmp.reverse() })
}
