//! 直接以原始出现核对实际父边和面积块，不从候选的边数推断支撑种类。
use super::{Batch, Geometry, Parent, Point, RoundSupport, SourceEdge};
use super::super::verify::{self, Blocks};
use crate::algebraic::general::{check, geometry::Carrier};
use crate::error::{observe, rejected, require};
use crate::segment_profile::ClearanceSupport;
use core::cmp::Ordering::{Equal, Greater};
use cosmos_foundation::Result;
use cosmos_intersection::ArcDirection;
use cosmos_support_checker::DirectedFragment::{Arc, Segment};

/// 半径按正直径出现顺序，父边按原支撑定义，面积块按原号和局部角色同时核销。
/// 三者及全部子片必须恰好耗尽。每项有限次精确核验，游标无额外动态表。
pub(super) fn check(g: &mut Geometry<'_, '_>, input: [&[RoundSupport]; 2], batch: &Batch<'_>) -> Result<()> {
    let draft = &batch.draft;
    require(!draft.blocks.single_chain)?;
    check::check_carriers(g, &draft.blocks)?;
    let mut blocks = Blocks::new(&draft.blocks);
    let mut radii = batch.radii.as_slice().iter();
    let mut parents = draft.parents.as_slice().iter();
    let slices = draft.arcs.as_slice();
    for (id, original) in input.into_iter().flatten().enumerate() {
        observe(g.eval.cancel)?;
        if original.diameter_nm == 0 { continue; }
        let &pair = radii.next().ok_or_else(rejected)?;
        verify::radius(g, u64::from(original.diameter_nm), pair)?;
        let r = pair[0];
        match original.support {
            ClearanceSupport::Point(p) => {
                let center = [g.integer(i64::from(p.x()))?, g.integer(i64::from(p.y()))?];
                blocks.cap(g, id, 0, center, r)?;
            }
            ClearanceSupport::Fragment(part) => {
                let parent = parents.next().ok_or_else(rejected)?;
                let edge = parent.edge;
                let [a,b] = edge.endpoints;
                match part {
                    Segment { start, end } => {
                        at(g, a, start)?;
                        at(g, b, end)?;
                        line(g, edge)?;
                    }
                    Arc { start, end, center, direction } => {
                        let (s,t) = match direction {
                            ArcDirection::Counterclockwise => (a,b),
                            ArcDirection::Clockwise => (b,a),
                        };
                        at(g, s, start)?;
                        at(g, t, end)?;
                        circle(g, parent, center)?;
                    }
                }
                blocks.edge(g, id, parent, slices, r)?;
                blocks.cap(g, id, 0, a, r)?;
                blocks.cap(g, id, 1, b, r)?;
            }
            ClearanceSupport::Circle { center, through } => {
                let first = parents.next().ok_or_else(rejected)?;
                let second = parents.next().ok_or_else(rejected)?;
                let c = [center.x(), center.y()];
                circle(g, first, c)?;
                circle(g, second, c)?;
                let [a,b] = first.edge.endpoints;
                let [u,v] = second.edge.endpoints;
                at(g, a, [through.x(), through.y()])?;
                require(g.cmp_point(a,v)? == Equal && g.cmp_point(b,u)? == Equal)?;
                // 验证圆心是两个接缝点的中点。不能仅凭两片首尾相接推断对拓。
                for axis in 0..2 {
                    let twice = g.integer(2 * i64::from(c[axis]))?;
                    require(g.with_base([a[axis],b[axis],twice], 16, |w,[x,y,d]| {
                        let sum = w.add(x,y)?;
                        let gap = w.sub(sum,d)?;
                        Ok(w.sign(gap)? == Equal)
                    })?)?;
                }
                blocks.edge(g, id, first, slices, r)?;
                blocks.edge(g, id, second, slices, r)?;
            }
        }
    }
    require(radii.next().is_none() && parents.next().is_none())?;
    blocks.finish(slices.len())
}

fn at(g: &mut Geometry<'_, '_>, actual: Point, [x,y]: [i32; 2]) -> Result<()> {
    g.eval.check_base(&g.numbers, actual, 0)?;
    let expected = [g.integer(i64::from(x))?, g.integer(i64::from(y))?];
    require(g.cmp_point(actual, expected)? == Equal)
}

/// 原端点相异。核对两次关联及非零法向即可确定载线，无需复算生成时的系数。
fn line(g: &mut Geometry<'_, '_>, edge: SourceEdge) -> Result<()> {
    let Carrier::Line([a,b,c]) = edge.carrier else { return Err(rejected()); };
    g.eval.check_base(&g.numbers, [a,b,c], 0)?;
    require(edge.arc.is_none() && (g.sign(a)? != Equal || g.sign(b)? != Equal))?;
    for [x,y] in edge.endpoints {
        require(g.with_base([a,b,c,x,y], 24, |w,[a,b,c,x,y]| {
            let ax = w.mul(a,x)?;
            let by = w.mul(b,y)?;
            let sum = w.add(ax,by)?;
            let gap = w.sub(sum,c)?;
            Ok(w.sign(gap)? == Equal)
        })?)?;
    }
    Ok(())
}

/// 父圆半径由正根和两端关联决定。即使整周两半使用不同载体记录也各自核对。
fn circle(g: &mut Geometry<'_, '_>, parent: &Parent, expected: [i32; 2]) -> Result<()> {
    let edge = parent.edge;
    let Carrier::Circle { center, rho, radius } = edge.carrier else { return Err(rejected()); };
    require(matches!(edge.arc, Some(ArcDirection::Counterclockwise)))?;
    at(g, center, expected)?;
    g.eval.check_base(&g.numbers, [rho], 0)?;
    g.eval.check_base(&g.numbers, [radius], 1)?;
    require(g.with_base([rho,radius], 16, |w,[s,r]| {
        let square = w.mul(r,r)?;
        let gap = w.sub(square,s)?;
        Ok(w.sign(r)? == Greater && w.sign(gap)? == Equal)
    })?)?;
    for point in edge.endpoints {
        g.eval.check_base(&g.numbers, point, 0)?;
        verify::on_circle(g, center, rho, point)?;
    }
    Ok(())
}
