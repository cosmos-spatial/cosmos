//! 对已核代数材料和正长接触曲段直接积分，无须转换为普通数域。
pub(super) mod scalar;
#[cfg(test)]
mod tests;

use super::{
    angle::Angles, evaluate::{Certificate, arc, segment}, geometry::{Vector, difference}, source::Source,
};
use crate::algebraic::{
    AlgebraicBoundaryPiece as Piece, AlgebraicBoundaryPieceView as View, AlgebraicCoordinate, AlgebraicPoint,
    AlgebraicRationalView, AlgebraicScalarView,
};
use crate::error::{capacity_error, observe, rejected};
use core::mem::size_of;
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::ArcDirection;
use cosmos_numeric::dyadic::{DyadicContext, DyadicInterval};

struct Circle<'l> {
    center: Vector<'l>,
    squared: DyadicInterval<'l>,
    radius: DyadicInterval<'l>,
    direction: ArcDirection,
}

/// 真实视图、两组端点、圆、单标量根表和有向舍入暂存。复用普通度量已计的积分及冻结控制。
pub(super) fn control(outer: u64) -> Result<u64> {
    let extra = size_of::<(
        [View<'_>; 6], [AlgebraicScalarView<'_>; 12], [AlgebraicRationalView<'_>; 6],
        [AlgebraicPoint; 4], [AlgebraicCoordinate; 6], [Circle<'_>; 4], [Vector<'_>; 10],
        [DyadicInterval<'_>; 40], [[u32; 4]; 6], [usize; 24], [i128; 12],
    )>() as u64;
    outer.checked_add(extra).ok_or_else(capacity_error)
}

/// @brief 按每条实际规范片的方向积分。所有闭游走共用原点，孔壁的负面积项不影响长度。
/// @pre 已签发的区域真边各覆盖一次，余曲集合中正长开片互不重叠，整圆已分片。
/// 有向行程按原始经过的开部筛选，允许同一几何多次出现，端点不增长度。
/// @post 分母正下界未分离时放弃整轮，不发布局部和。成功时交还与本源绑定的区间证据。
/// @complexity 逐片固定数量的区间算术，每条弧至多一次折合角求值。按实际位长计量。
pub(super) fn evaluate<'s, 'l>(
    source: Source<'s>, requested: u32, ctx: &DyadicContext<'l, '_>, cancel: CancellationToken<'_>,
) -> Result<Option<Certificate<'s, 'l>>> {
    let origin = [ctx.zero(), ctx.zero()];
    let anchor = source.is_region().then_some(&origin);
    let mut angles = Angles::new();
    let mut length = ctx.zero();
    let mut twice = ctx.zero();
    for i in 0..source.edge_count() {
        observe(cancel)?;
        let piece = match source {
            Source::Algebraic(region) => region.piece_view(i),
            Source::Curves(curves) => curves.piece(i),
            Source::Run(run) => Some(run.piece(i)?),
            Source::Visits(window) => {
                let Some(piece) = window.selected(i)? else { continue; };
                Some(piece)
            }
            _ => return Err(rejected()),
        }.ok_or_else(rejected)?;
        let Some((s, t, circle)) = decode(ctx, piece)? else { return Ok(None); };
        let delta = difference(ctx, &t, &s)?;
        let (area, span) = match circle {
            None => segment(ctx, &s, &t, &delta, anchor)?,
            Some(circle) => arc(ctx, &mut angles, [&s, &t], &delta, &circle.center, &circle.squared,
                &circle.radius, circle.direction, anchor)?,
        };
        if anchor.is_some() { twice = ctx.add(&twice, &area)?; }
        length = ctx.add(&length, &span)?;
    }
    let area = if anchor.is_some() {
        Some(ctx.intersect_nonnegative(ctx.half(&twice)?, None)?)
    } else { None };
    Ok(Some(Certificate {
        source, requested, fraction_bits: ctx.fraction_bits(), area,
        length: ctx.intersect_nonnegative(length, None)?, circle_walks: 0,
    }))
}

fn compact_point<'l>(ctx: &DyadicContext<'l, '_>, p: AlgebraicPoint) -> Result<Vector<'l>> {
    let [x, y] = p.coordinates();
    Ok([scalar::compact(ctx, x)?, scalar::compact(ctx, y)?])
}

fn point<'l>(
    ctx: &DyadicContext<'l, '_>, [x, y]: [AlgebraicScalarView<'_>; 2],
) -> Result<Option<Vector<'l>>> {
    let Some(x) = scalar::expanded(ctx, x)? else { return Ok(None); };
    let Some(y) = scalar::expanded(ctx, y)? else { return Ok(None); };
    Ok(Some([x, y]))
}

fn decode<'l>(
    ctx: &DyadicContext<'l, '_>, piece: View<'_>,
) -> Result<Option<(Vector<'l>, Vector<'l>, Option<Circle<'l>>)>> {
    let (ends, circle) = match piece {
        View::Compact(p) => {
            let ([s, t], circle) = match p {
                Piece::Segment(s) => (s.endpoints(), None),
                Piece::Arc(a) => {
                    let radius = ctx.intersect_nonnegative(scalar::compact(ctx, a.radius())?, None)?;
                    let circle = Circle {
                        center: compact_point(ctx, a.center())?, squared: ctx.square(&radius)?,
                        radius, direction: a.direction(),
                    };
                    (a.endpoints(), Some(circle))
                }
                Piece::Expanded => return Err(rejected()),
            };
            return Ok(Some((compact_point(ctx, s)?, compact_point(ctx, t)?, circle)));
        }
        View::Segment(s) => (s.endpoints, None),
        View::Arc(a) => {
            let Some(center) = point(ctx, a.center)? else { return Ok(None); };
            let Some(squared) = scalar::expanded(ctx, a.radius_squared)? else { return Ok(None); };
            let squared = ctx.intersect_nonnegative(squared, None)?;
            let radius = ctx.sqrt(&squared)?;
            (a.endpoints, Some(Circle { center, squared, radius, direction: a.direction }))
        }
    };
    let Some(s) = point(ctx, ends[0])? else { return Ok(None); };
    let Some(t) = point(ctx, ends[1])? else { return Ok(None); };
    Ok(Some((s, t, circle)))
}
