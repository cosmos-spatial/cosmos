use super::{Fragments, Geometry, Point};
use crate::algebraic::general::{generate::Fragment, geometry::Carrier};
use crate::error::rejected;
use cosmos_foundation::Result;
use cosmos_intersection::algebraic_pair::{AlgebraicCarrier, AlgebraicPair, intersect_algebraic_carriers};
use core::cmp::Ordering;

pub(super) fn intersect(
    g: &mut Geometry<'_, '_>, fragments: &Fragments<'_>, a: usize, b: usize,
) -> Result<[Option<(usize,Point)>; 4]> {
    let first = fragments.pieces.as_slice()[a];
    let second = fragments.pieces.as_slice()[b];
    let first_carrier = fragments.carriers.as_slice()[first.carrier];
    let second_carrier = fragments.carriers.as_slice()[second.carrier];
    let mut result = [None;4];
    for (target,value) in result.iter_mut().zip(intersect_fragments(g,first,first_carrier,second,second_carrier)?) {
        *target = value.map(|(side,p)| ([a,b][side],p));
    }
    Ok(result)
}

pub(in crate::algebraic::general) fn intersect_fragments(
    g:&mut Geometry<'_, '_>,first:Fragment,first_carrier:Carrier,second:Fragment,second_carrier:Carrier,
) -> Result<[Option<(usize,Point)>;4]> {
    if meet_only_at_endpoints(g,first.endpoints,second.endpoints)? {return Ok([None;4]);}
    let [a,b] = [0,1];
    let [aa,ab,ac] = first_carrier.coefficients();
    let [ba,bb,bc] = second_carrier.coefficients();
    let mut coincident = first.carrier == second.carrier;
    let mut out = [None;4];
    if !coincident {
        let values = g.eval.construct(&mut g.numbers, [aa,ab,ac,ba,bb,bc], 90, |w, terms| {
            let [aa,ab,ac,ba,bb,bc] = terms.map(|t| t.numerator.constant);
            let carrier = |source, terms| match source {
                Carrier::Line(_) => AlgebraicCarrier::Line(terms),
                Carrier::Circle { .. } => AlgebraicCarrier::Circle(terms),
            };
            let result = intersect_algebraic_carriers(w, carrier(first_carrier,[aa,ab,ac]),carrier(second_carrier,[ba,bb,bc]))?;
            coincident = matches!(result, AlgebraicPair::Coincident);
            Ok(match result {
                AlgebraicPair::One(p) => [Some(p.0[0]),Some(p.0[1]),None,None],
                AlgebraicPair::Two([p,q]) => [Some(p.0[0]),Some(p.0[1]),Some(q.0[0]),Some(q.0[1])],
                _ => [None;4],
            })
        })?;
        let [[x,y],[u,v]] = [[values[0],values[1]],[values[2],values[3]]];
        for (index, pair) in [[x,y],[u,v]].into_iter().enumerate() {
            if let [Some(x),Some(y)] = pair {
                let point = [x,y];
                if contains(g, first, first_carrier, point)? && contains(g, second, second_carrier, point)? {
                    out[2*index] = Some((a,point));
                    out[2*index+1] = Some((b,point));
                }
            }
        }
    }
    if coincident {
        for (index, (owner, other, carrier, point)) in [
            (a,first,first_carrier,second.endpoints[0]), (a,first,first_carrier,second.endpoints[1]),
            (b,second,second_carrier,first.endpoints[0]), (b,second,second_carrier,first.endpoints[1]),
        ].into_iter().enumerate() {
            if contains(g, other, carrier, point)? { out[index] = Some((owner,point)); }
        }
    }
    Ok(out)
}

/// @brief 若某个严格单调轴的闭区间只共享一个投影端，真实交集至多是双方已有端点。
/// @pre 调用方已把闭圆片切在各轴极值，且事件批已加入源端点。
/// @post 返回真时无需另造点或重合开段。退化轴或重叠轴要求其它轴证明。
fn meet_only_at_endpoints(g:&mut Geometry<'_, '_>,a:[Point;2],b:[Point;2])->Result<bool> {
    for axis in 0..2 {
        let (mut x,mut y)=(a[0][axis],a[1][axis]);
        let (mut u,mut v)=(b[0][axis],b[1][axis]);
        match g.cmp(x,y)? {
            Ordering::Less=>(),
            Ordering::Greater=>core::mem::swap(&mut x,&mut y),
            Ordering::Equal=>continue,
        }
        match g.cmp(u,v)? {
            Ordering::Less=>(),
            Ordering::Greater=>core::mem::swap(&mut u,&mut v),
            Ordering::Equal=>continue,
        }
        if g.cmp(y,u)?==Ordering::Equal || g.cmp(v,x)?==Ordering::Equal {return Ok(true);}
    }
    Ok(false)
}

/// 载体关联由交点构造或重合前件给定。闭象限弧和直段均由两轴端点界与支侧完整确定。
pub(in crate::algebraic::general) fn contains(
    g: &mut Geometry<'_, '_>, fragment: Fragment, carrier: Carrier, point: Point,
) -> Result<bool> {
    let [a,b] = fragment.endpoints;
    for axis in 0..2 {
        let first = g.cmp(a[axis],point[axis])?;
        let last = g.cmp(b[axis],point[axis])?;
        if first == last && first != Ordering::Equal { return Ok(false); }
    }
    if let Carrier::Circle { center, .. } = carrier {
        for axis in 0..2 {
            let mut side = g.cmp(a[axis],center[axis])?;
            if side == Ordering::Equal { side = g.cmp(b[axis],center[axis])?; }
            if side == Ordering::Equal { return Err(rejected()); }
            let tested = g.cmp(point[axis],center[axis])?;
            if tested != Ordering::Equal && tested != side { return Ok(false); }
        }
    }
    Ok(true)
}
