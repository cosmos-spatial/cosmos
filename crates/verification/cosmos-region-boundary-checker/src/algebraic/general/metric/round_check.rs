//! 独立按端盘、闭角与径向距离判定弧或整周。既不重放投影，也不再作整数二分。
use super::{Arena,Edge,Point,Scalar,candidate::dot,disk::{det,read_edge},feature::{Carrier,difference}};
use super::{round_angle::{Sector,normal,radial,scale},stroke_check::{StrokeCheck,radical}};
use super::super::{generate::Fragments,geometry::Geometry};
use crate::{Disk,segment_profile::{ClearanceSupport,RoundSupport}};
use core::cmp::Ordering::{self,Equal,Greater,Less};
use cosmos_foundation::Result;
use cosmos_pointset_checker::{Point as P0,RawPoint32};
use cosmos_region_boundary::round_segment_clearance::RoundSegment;
use cosmos_support_checker::DirectedFragment::{Arc,Segment};

struct Annulus {
    center:Point,
    rho:Scalar,
    d2:Scalar,
    sector:Sector,
}

pub(in crate::algebraic::general) fn control() -> u64 {
    core::mem::size_of::<(
        [Annulus;4],[Sector;6],[Point;64],[Scalar;112],[Edge;8],[Disk;8],
        [Option<super::Feature>;8],[Ordering;18],[P0;12],[i128;24],
    )>() as u64
}

fn coordinates(w:&mut Arena<'_, '_>,[x,y]:[i32;2]) -> Result<Point> {
    Ok([Scalar::integer(w,i128::from(x))?,Scalar::integer(w,i128::from(y))?])
}

impl StrokeCheck<'_, '_> {
    /// @brief 以原项的 D+2m 核验目标闭片到真实支撑的距离序。
    /// @pre 原项经 P0 合法性校验且正宽。目标片已在载体上，圆片为闭象限内的真弧。
    /// @post 端盘覆盖角域边界。在径向角域内仅比较真实片端点、载体交点与驻点。
    /// @complexity 每对常数次精确运算，位长另计。独占暂存，失败不保存检查结论。
    pub(in crate::algebraic::general) fn round(
        &mut self,g:&Geometry<'_, '_>,f:&Fragments<'_>,i:usize,row:RoundSupport,m:u32,
    ) -> Result<Ordering> {
        let diameter_nm = row.diameter_nm;
        let point = |[x,y]:[i32;2]| P0::try_from_i32(RawPoint32::new(x,y));
        let w = &mut self.w;
        w.trim(self.base);
        let (center,u,sector,caps) = match row.support {
            ClearanceSupport::Point(center) =>
                return self.cap.check_at(g,f,i,Disk { center,diameter_nm },m),
            ClearanceSupport::Fragment(Segment { start,end }) => {
                let center = [point(start)?,point(end)?];
                return self.check_at(g,f,i,RoundSegment { center,diameter_nm },m);
            }
            ClearanceSupport::Fragment(Arc { start,end,center,direction }) => {
                let mut caps = Greater;
                for endpoint in [start,end] {
                    let disk = Disk { center:point(endpoint)?,diameter_nm };
                    caps = caps.min(self.cap.check_at(g,f,i,disk,m)?);
                    if caps==Less { return Ok(Less); }
                }
                let c = coordinates(w,center)?;
                let a = coordinates(w,start)?;
                let b = coordinates(w,end)?;
                let u = difference(w,a,c)?;
                let v = difference(w,b,c)?;
                (c,u,Sector::new(w,[u,v],direction)?,caps)
            }
            ClearanceSupport::Circle { center,through } => {
                let c = coordinates(w,[center.x(),center.y()])?;
                let a = coordinates(w,[through.x(),through.y()])?;
                (c,difference(w,a,c)?,Sector::full(),Greater)
            }
        };
        let d = i128::from(diameter_nm)+2*i128::from(m);
        let band = Annulus { center,rho:dot(w,u,u)?,d2:Scalar::integer(w,d*d)?,sector };
        let edge = read_edge(w,g,f,i)?;
        Ok(caps.min(band.compare(w,edge)?))
    }
}

impl Annulus {
    fn compare(&self,w:&mut Arena<'_, '_>,edge:Edge) -> Result<Ordering> {
        let mut best = Greater;
        for p in edge.ends {
            let v = difference(w,p,self.center)?;
            if self.sector.contains(w,v)? {
                let s = dot(w,v,v)?;
                best = best.min(radial(w,s,self.rho,self.d2)?);
                if best==Less { return Ok(best); }
            }
        }
        let [a,b] = edge.ends;
        let inside = match edge.carrier {
            Carrier::Line(_) => self.line(w,a,b)?,
            Carrier::Circle { center,squared_radius,direction } => {
                let rays = [difference(w,a,center)?,difference(w,b,center)?];
                let target = Sector::new(w,rays,direction)?;
                self.circle(w,center,squared_radius,target)?
            }
        };
        Ok(best.min(inside))
    }

    /// 直片 A+t v。圆心垂足给出唯一径向驻点。两交根需分别核参数和支撑角。
    fn line(&self,w:&mut Arena<'_, '_>,a:Point,b:Point) -> Result<Ordering> {
        let v = difference(w,b,a)?;
        let n = [v[1].neg(w)?,v[0]];
        let offset = difference(w,self.center,a)?;
        let length = dot(w,v,v)?;
        let projection = dot(w,v,offset)?;
        let h = det(w,v,offset)?;
        let minus = h.neg(w)?;
        let base = scale(w,n,minus)?;
        let rr = self.rho.mul(w,length)?;
        let hh = h.square(w)?;
        let delta = rr.sub(w,hh)?;
        if delta.sign(w)?!=Less {
            let last = projection.sub(w,length)?;
            for sign in [Scalar::ONE,Scalar::ONE.neg(w)?] {
                if radical(w,projection,sign,delta)?==Less || radical(w,last,sign,delta)?==Greater { continue; }
                let weight = scale(w,v,sign)?;
                if self.sector.root(w,base,weight,delta)? { return Ok(Less); }
            }
        }
        if projection.sign(w)?==Less || projection.compare(w,length)?==Greater || !self.sector.contains(w,base)? {
            return Ok(Greater);
        }
        let bound = self.d2.mul(w,length)?;
        radial(w,hh,rr,bound)
    }

    /// 同心时，角域有交必有一侧端点落入另一侧。端盘与真实片端已全部核过。
    /// 非同心时，两载体交点之外的内点径向极值只能在圆心连线上。
    fn circle(&self,w:&mut Arena<'_, '_>,center:Point,sigma:Scalar,target:Sector) -> Result<Ordering> {
        let axis = difference(w,center,self.center)?;
        let k = dot(w,axis,axis)?;
        if k.sign(w)?==Equal { return Ok(Greater); }
        let a = k.add(w,self.rho)?.sub(w,sigma)?;
        let twice = k.add(w,k)?;
        let four = Scalar::integer(w,4)?;
        let lhs = k.mul(w,self.rho)?.mul(w,four)?;
        let aa = a.square(w)?;
        let delta = lhs.sub(w,aa)?;
        if delta.sign(w)?!=Less {
            let b = a.sub(w,twice)?;
            let from_source = scale(w,axis,a)?;
            let from_target = scale(w,axis,b)?;
            let n = [axis[1].neg(w)?,axis[0]];
            for sign in [Scalar::ONE,Scalar::ONE.neg(w)?] {
                let weight = scale(w,n,sign)?;
                if self.sector.root(w,from_source,weight,delta)? && target.root(w,from_target,weight,delta)? {
                    return Ok(Less);
                }
            }
        }
        let opposite = [axis[0].neg(w)?,axis[1].neg(w)?];
        let mut best = Greater;
        for (positive,ray) in [(true,axis),(false,opposite)] {
            if !target.contains(w,ray)? { continue; }
            // 从支撑圆心看，负法向驻点的方向由 1−√(σ/k) 的符号决定。
            let side = if positive { Greater } else { k.compare(w,sigma)? };
            if side==Equal {
                best = best.min(radial(w,Scalar::ZERO,self.rho,self.d2)?);
            } else {
                let direction = if side==Less { opposite } else { axis };
                if self.sector.contains(w,direction)? {
                    best = best.min(normal(w,k,sigma,self.rho,self.d2,positive)?);
                }
            }
        }
        Ok(best)
    }
}
