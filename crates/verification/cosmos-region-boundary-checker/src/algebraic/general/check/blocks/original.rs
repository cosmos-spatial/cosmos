use super::{ArcDirection,Carrier,Fragment,Fragments,Geometry,Ordering,Point,SourceEdge,require};
use crate::algebraic::general::events::carrier_order;
use crate::error::rejected;
use cosmos_foundation::Result;

pub(in crate::algebraic::general) fn verify(g:&mut Geometry<'_, '_>,fragments:&Fragments<'_>,pieces:&[Fragment],source:SourceEdge) -> Result<()> {
    let first=pieces.first().ok_or_else(rejected)?;
    let last=pieces.last().ok_or_else(rejected)?;
    require(g.cmp_point(first.endpoints[0],source.endpoints[0])?==Ordering::Equal)?;
    require(g.cmp_point(last.endpoints[1],source.endpoints[1])?==Ordering::Equal)?;
    if source.arc.is_none() {require(pieces.len()==1)?;}
    for (i,piece) in pieces.iter().enumerate() {
        require(piece.arc.as_ref().map(core::mem::discriminant)==source.arc.as_ref().map(core::mem::discriminant))?;
        let carrier=*fragments.carriers.as_slice().get(piece.carrier).ok_or_else(rejected)?;
        require(carrier_order(g,carrier,source.carrier)?==Ordering::Equal)?;
        if i>0 {require(g.cmp_point(pieces[i-1].endpoints[1],piece.endpoints[0])?==Ordering::Equal)?;}
        if let Carrier::Circle {center,radius,..}=carrier {
            let Carrier::Circle {radius:source_radius,..}=source.carrier else {return Err(rejected());};
            require(g.cmp(radius,source_radius)?==Ordering::Equal)?;
            let mut endpoints=piece.endpoints;
            let mut full=source.endpoints;
            if matches!(source.arc,Some(ArcDirection::Clockwise)) {
                endpoints.swap(0,1);
                full.swap(0,1);
            }
            let [p,q]=endpoints;
            require(quadrant(g,center,p,q)?)?;
            require(order(g,center,full[0],p,q)?==Ordering::Less)?;
            require(order(g,center,full[0],q,full[1])?!=Ordering::Greater)?;
        }
    }
    Ok(())
}

pub(super) fn quadrant(g:&mut Geometry<'_, '_>,center:Point,p:Point,q:Point) -> Result<bool> {
    let mut upper=false;
    for axis in 0..2 {
        let a=g.cmp(p[axis],center[axis])?;
        let b=g.cmp(q[axis],center[axis])?;
        if a!=Ordering::Equal && b!=Ordering::Equal && a!=b {return Ok(false);}
        if a==Ordering::Equal && b==Ordering::Equal {return Ok(false);}
        if axis==1 {upper=a==Ordering::Greater || b==Ordering::Greater;}
    }
    // 已按 CCW 解读。闭象限中的横坐标严格单调，只允许实际短弧的方向。
    // 比较坐标真值，保留冻结端点可能各自携带的不同外根。
    let expected=if upper {Ordering::Greater} else {Ordering::Less};
    Ok(g.cmp(p[0],q[0])?==expected)
}

fn order(g:&mut Geometry<'_, '_>,c:Point,origin:Point,x:Point,y:Point) -> Result<Ordering> {
    let first=g.angle(c,x,origin)?==Ordering::Less;
    let last=g.angle(c,y,origin)?==Ordering::Less;
    if first!=last {return Ok(first.cmp(&last));}
    g.angle(c,x,y)
}
