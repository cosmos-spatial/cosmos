//! 只在同一原始出现内构造邻域。共享端点的两条线可能需要不同的端盘。
use super::{Batch, Buffer, Draft, Geometry, Point, RoundSupport, SourceEdge};
use crate::algebraic::general::{generate::Fragments, geometry::Carrier};
use crate::error::observe;
use crate::segment_profile::ClearanceSupport;
use cosmos_foundation::Result;
use cosmos_intersection::ArcDirection::{Clockwise, Counterclockwise};
use cosmos_runtime::ResourceLedger;
use cosmos_support_checker::DirectedFragment::{Arc, Segment};

/// 正半径点生成闭盘，片段生成条带或扇区再加两个端盘。整圆没有端点，
/// 两半扇区在径向边接合。每项生成常数个块，扩容由同一工作集控制。
pub(super) fn stage<'l>(
    g: &mut Geometry<'l, '_>, input: [&[RoundSupport]; 2], count: usize, ledger: &'l ResourceLedger,
) -> Result<Batch<'l>> {
    let cancel = g.eval.cancel;
    let mut draft = Draft {
        blocks: Fragments::empty(ledger)?, parents: Buffer::new(ledger, 0)?, arcs: Buffer::new(ledger, 0)?,
    };
    let mut radii = Buffer::new(ledger, count)?;
    for (id, item) in input[0].iter().chain(input[1]).enumerate() {
        observe(cancel)?;
        if item.diameter_nm == 0 { continue; }
        let d = g.integer(i64::from(item.diameter_nm))?;
        let pair = super::super::radius(g, u64::from(item.diameter_nm), d)?;
        radii.push(pair, cancel)?;
        match item.support {
            ClearanceSupport::Point(p) => {
                let center = point(g, [p.x(), p.y()].map(i64::from))?;
                draft.blocks.disk(g, center, pair, id, 0)?;
            }
            ClearanceSupport::Fragment(part) => {
                let edge = match part {
                    Segment { start, end } => {
                        let a = point(g, start.map(i64::from))?;
                        let b = point(g, end.map(i64::from))?;
                        SourceEdge { carrier: g.radial_line(a, b)?, endpoints: [a,b], arc: None }
                    }
                    Arc { start, end, center, direction } => {
                        let center = center.map(i64::from);
                        let carrier = circle(g, center, start.map(i64::from))?;
                        let mut endpoints = [point(g, start.map(i64::from))?, point(g, end.map(i64::from))?];
                        if matches!(direction, Clockwise) { endpoints.swap(0, 1); }
                        SourceEdge { carrier, endpoints, arc: Some(Counterclockwise) }
                    }
                };
                draft.edge(g, edge, pair[0], id)?;
                for (local, cap) in edge.endpoints.into_iter().enumerate() {
                    draft.blocks.disk(g, cap, pair, id, local)?;
                }
            }
            ClearanceSupport::Circle { center, through } => {
                let c = [center.x(), center.y()].map(i64::from);
                let t = [through.x(), through.y()].map(i64::from);
                let carrier = circle(g, c, t)?;
                let a = point(g, t)?;
                // 对拓点可能在输入窗口外。两个坐标的绝对值至多 3×10⁹。
                let b = point(g, [2*c[0]-t[0], 2*c[1]-t[1]])?;
                for endpoints in [[a,b], [b,a]] {
                    let edge = SourceEdge { carrier, endpoints, arc: Some(Counterclockwise) };
                    draft.edge(g, edge, pair[0], id)?;
                }
            }
        }
    }
    Ok(Batch { draft, radii })
}

fn point(g: &mut Geometry<'_, '_>, [x,y]: [i64; 2]) -> Result<Point> {
    Ok([g.integer(x)?, g.integer(y)?])
}

/// 圆心及原始圆上点均经 P0 校验，差的平方和至多 8×10¹⁸，严格为正。
fn circle(g: &mut Geometry<'_, '_>, c: [i64; 2], p: [i64; 2]) -> Result<Carrier> {
    let (dx,dy) = (p[0]-c[0], p[1]-c[1]);
    let rho = g.integer(dx*dx + dy*dy)?;
    Ok(Carrier::Circle { center: point(g, c)?, rho, radius: g.sqrt_rational(rho)? })
}
