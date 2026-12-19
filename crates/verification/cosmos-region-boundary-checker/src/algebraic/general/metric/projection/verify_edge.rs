//! 从原片和实参帧验证每个极值的界与达值。核验不调用生产驻点构造与角序。
use super::super::{Arena, Edge, Point, Scalar, feature::Carrier};
use super::scalar::import;
use crate::error::require;
use core::cmp::Ordering::{Equal, Greater, Less};
use cosmos_foundation::Result;
use cosmos_intersection::{ArcDirection, RationalInputLimbs};

fn dot(w: &mut Arena<'_, '_>, [a,b]: Point, [x,y]: Point) -> Result<Scalar> {
    let ax = a.mul(w,x)?;
    let by = b.mul(w,y)?;
    ax.add(w,by)
}

/// 将目标射线作为角序起点。y<0 的下半圆在后，同半圆上 x 沿上半圆递减、下半圆递增。
/// 闭弧包含切口当且仅当端点在切口上或按逆时针遍历从大角回到小角。
pub(super) fn on_arc(
    w: &mut Arena<'_, '_>, center: Point, ray: Point, ends: [Point;2], direction: ArcDirection,
) -> Result<bool> {
    let rotate = |w: &mut Arena<'_, '_>, p: Point| -> Result<_> {
        let v = [p[0].sub(w,center[0])?, p[1].sub(w,center[1])?];
        let x = dot(w,ray,v)?;
        let [u,v] = [ray[0].mul(w,v[1])?,ray[1].mul(w,v[0])?];
        let y = u.compare(w,v)?;
        Ok((y == Less, x, y == Equal && x.sign(w)? == Greater))
    };
    let [mut a,mut b] = [rotate(w,ends[0])?,rotate(w,ends[1])?];
    if a.2 || b.2 { return Ok(true); }
    if matches!(direction,ArcDirection::Clockwise) { core::mem::swap(&mut a,&mut b); }
    if a.0 != b.0 { return Ok(a.0); }
    let order = a.1.compare(w,b.1)?;
    require(order != Equal)?;
    Ok(order == if a.0 { Greater } else { Less })
}

/// @brief 从参数恢复 d·(O+t d)。每侧必须界住两个实际端点，并有取等的端点或驻点。
/// @pre 实际片已发布。弧为不同端点间的有向真弧，平方半径为正。帧已核且方向非零。
/// @post 若驻点在弧上，平方关系与支号唯一确定极值。否则极值必在端点。
/// @complexity 每片常数次根式比较，另计真值消元和有理位长。不依赖角度近似。
pub(super) fn verify(
    w: &mut Arena<'_, '_>, frame: [RationalInputLimbs<'_>;4], edge: Edge, pair: [&[u32];2],
) -> Result<()> {
    let [ox,oy,dx,dy] = frame;
    let origin = [Scalar([w.rational(ox)?,1]),Scalar([w.rational(oy)?,1])];
    let d = [Scalar([w.rational(dx)?,1]),Scalar([w.rational(dy)?,1])];
    let endpoints = [dot(w,d,edge.ends[0])?,dot(w,d,edge.ends[1])?];
    for (i,words) in pair.into_iter().enumerate() {
        let t = import(w,words)?;
        let x = t.mul(w,d[0])?.add(w,origin[0])?;
        let y = t.mul(w,d[1])?.add(w,origin[1])?;
        let s = dot(w,d,[x,y])?;
        let branch = if i == 0 {Less} else {Greater};
        let bounds = [s.compare(w,endpoints[0])?,s.compare(w,endpoints[1])?];
        require(!bounds.contains(&branch.reverse()))?;
        if let Carrier::Circle { center, squared_radius, direction } = edge.carrier {
            let ray = if i == 0 { [d[0].neg(w)?, d[1].neg(w)?] } else { d };
            if on_arc(w,center,ray,edge.ends,direction)? {
                let mid = dot(w,center,d)?;
                let delta = s.sub(w,mid)?;
                require(delta.sign(w)? == branch)?;
                let norm = dot(w,d,d)?;
                let expected = squared_radius.mul(w,norm)?;
                require(delta.square(w)?.compare(w,expected)? == Equal)?;
                continue;
            }
        }
        require(bounds.contains(&Equal))?;
    }
    Ok(())
}

/// @brief 孤点必须在两个实交付端都满足正交条件。方向非零，故此参数唯一。
/// @post 不使用生成侧的投影除法。每点两次代回，另计表达式与精确消元成本。
pub(super) fn verify_point(
    w: &mut Arena<'_, '_>, frame: [RationalInputLimbs<'_>;4], point: Point, pair: [&[u32];2],
) -> Result<()> {
    let [ox,oy,dx,dy] = frame;
    let origin = [Scalar([w.rational(ox)?,1]),Scalar([w.rational(oy)?,1])];
    let d = [Scalar([w.rational(dx)?,1]),Scalar([w.rational(dy)?,1])];
    for words in pair {
        let t = import(w,words)?;
        let x = t.mul(w,d[0])?.add(w,origin[0])?;
        let y = t.mul(w,d[1])?.add(w,origin[1])?;
        let residual = [point[0].sub(w,x)?, point[1].sub(w,y)?];
        require(dot(w,d,residual)?.sign(w)? == Equal)?;
    }
    Ok(())
}
