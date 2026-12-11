use super::{ArcDirection,Carrier,Fragment,Fragments,Geometry,Ordering,Point,SourceEdge,Value,cross,require};
use crate::error::rejected;
use cosmos_foundation::Result;

pub(in crate::algebraic::general) fn sector(
    g:&mut Geometry<'_, '_>,f:&Fragments<'_>,pieces:&[Fragment],parent:Fragment,source:SourceEdge,r:Value,
) -> Result<()> {
    let Carrier::Circle {center,radius,..}=source.carrier else {return Err(rejected());};
    let mut expected=parent.endpoints;
    if matches!(parent.arc,Some(ArcDirection::Clockwise)) {expected.swap(0,1);}
    let outer=pieces.first().ok_or_else(rejected)?;
    require(matches!(outer.arc,Some(ArcDirection::Counterclockwise)))?;
    check_circle(g,f,*outer,center,radius,r,false)?;
    for (a,b) in expected.into_iter().zip(outer.endpoints) {
        require(cross(g,center,a,b)?==[Ordering::Equal,Ordering::Greater])?;
    }
    let has_inner=g.cmp(radius,r)?==Ordering::Greater;
    let closing=if has_inner {
        let [_,wall,inner,closing]=pieces else {return Err(rejected());};
        require(wall.arc.is_none())?;
        require(matches!(inner.arc,Some(ArcDirection::Clockwise)))?;
        check_circle(g,f,*inner,center,radius,r,true)?;
        for (a,b) in expected.into_iter().rev().zip(inner.endpoints) {
            require(cross(g,center,a,b)?==[Ordering::Equal,Ordering::Greater])?;
        }
        closing
    } else {
        let [_,wall,closing]=pieces else {return Err(rejected());};
        require(wall.arc.is_none())?;
        require(g.cmp_point(wall.endpoints[1],center)?==Ordering::Equal)?;
        closing
    };
    require(closing.arc.is_none())
}

pub(in crate::algebraic::general) fn cap(g:&mut Geometry<'_, '_>,f:&Fragments<'_>,pieces:&[Fragment],center:Point,r:Value)->Result<()> {
    require(pieces.len()==4)?;
    let zero=g.integer(0)?;
    for (piece,[x_sign,y_sign]) in pieces.iter().zip([
        [Ordering::Greater,Ordering::Equal],[Ordering::Equal,Ordering::Greater],
        [Ordering::Less,Ordering::Equal],[Ordering::Equal,Ordering::Less],
    ]) {
        require(matches!(piece.arc,Some(ArcDirection::Counterclockwise)))?;
        check_circle(g,f,*piece,center,zero,r,false)?;
        let [x,y]=piece.endpoints[0];
        require(g.cmp(x,center[0])?==x_sign && g.cmp(y,center[1])?==y_sign)?;
    }
    Ok(())
}

fn check_circle(
    g:&mut Geometry<'_, '_>,f:&Fragments<'_>,piece:Fragment,center:Point,source:Value,r:Value,subtract:bool,
) -> Result<()> {
    let carrier=*f.carriers.as_slice().get(piece.carrier).ok_or_else(rejected)?;
    let Carrier::Circle {center:c,rho,radius}=carrier else {return Err(rejected());};
    require(g.cmp_point(center,c)?==Ordering::Equal)?;
    let valid=g.with_base([source,r,radius,rho],34,|w,[source,r,radius,rho]| {
        let expected=if subtract {w.sub(source,r)?} else {w.add(source,r)?};
        let gap=w.sub(radius,expected)?;
        let square=w.mul(expected,expected)?;
        let second=w.sub(rho,square)?;
        Ok(w.sign(expected)?==Ordering::Greater && w.sign(gap)?==Ordering::Equal && w.sign(second)?==Ordering::Equal)
    })?;
    require(valid)
}
