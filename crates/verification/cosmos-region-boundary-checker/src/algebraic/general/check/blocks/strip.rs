use super::{Carrier,Fragment,Geometry,Ordering,Point,SourceEdge,Value,cross,require};
use crate::error::rejected;
use cosmos_foundation::Result;

pub(in crate::algebraic::general) fn verify(g:&mut Geometry<'_, '_>,pieces:&[Fragment],source:SourceEdge,r:Value) -> Result<()> {
    let &[a,b,c,d]=pieces else {return Err(rejected());};
    require(pieces.iter().all(|piece|piece.arc.is_none()))?;
    let Carrier::Line([u,v,_])=source.carrier else {return Err(rejected());};
    let [start,end]=source.endpoints;
    let corners=[a,b,c,d].map(|piece|piece.endpoints[0]);
    for i in 0..4 {
        // 每个连续转角严格左转，使四个同法向角按简单闭矩形顺序覆盖。
        require(cross(g,corners[(i+1)%4],corners[(i+2)%4],corners[i])?[0]==Ordering::Greater)?;
    }
    let [a,b,c,d]=corners;
    let mut valid=false;
    for (first,second) in [([a,d],[b,c]),([a,b],[c,d]),([b,c],[a,d]),([c,d],[a,b])] {
        if pair(g,start,first,[u,v],r)? && pair(g,end,second,[u,v],r)? {valid=true;break;}
    }
    require(valid)
}

fn pair(g:&mut Geometry<'_, '_>,[x,y]:Point,[[a,b],[c,d]]:[Point;2],[u,v]:Point,r:Value) -> Result<bool> {
    g.with_base([x,y,a,b,c,d,u,v,r],72,|w,[x,y,a,b,c,d,u,v,r]| {
        let ax=w.sub(a,x)?;
        let ay=w.sub(b,y)?;
        let cx=w.sub(c,x)?;
        let cy=w.sub(d,y)?;
        let sx=w.add(ax,cx)?;
        let sy=w.add(ay,cy)?;
        if w.sign(sx)?!=Ordering::Equal || w.sign(sy)?!=Ordering::Equal {return Ok(false);}
        let perpendicular=w.mul(ax,v)?;
        let vertical=w.mul(ay,u)?;
        let dot=w.sub(perpendicular,vertical)?;
        let a2=w.mul(ax,ax)?;
        let b2=w.mul(ay,ay)?;
        let norm=w.add(a2,b2)?;
        let squared=w.mul(r,r)?;
        let diff=w.sub(norm,squared)?;
        Ok(w.sign(dot)?==Ordering::Equal && w.sign(diff)?==Ordering::Equal)
    })
}
