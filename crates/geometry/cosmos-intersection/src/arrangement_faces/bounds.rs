use super::{
    geometry::{Geometry, carrier, coordinate, rational},
    height_key::HeightKey,
    storage::{ProbeEdgeSlot, ProbeHeightSlot},
};
use crate::{
    PrimitiveFragment,
    overlap_preflight::{invalid, observe},
};
use cosmos_foundation::Result;
use cosmos_numeric::QuadraticBranch;
use core::cmp::Ordering::{Equal, Greater, Less};

/// @brief 建立细分边的闭轴投影。极值来源保留原载体或顶点身份。
/// @pre 细分弧不跨越其内部左、右极值，正向为逆时针。
/// 因此上、下半弧的 x 分别严格递减、递增。该半圆的纵极值当且仅当 x=h
/// 属于边的闭横投影时加入。线段投影仅需端点。每边固定次精确比较。
pub(super) fn build(edges: &mut [ProbeEdgeSlot], geom: &mut Geometry<'_, '_>) -> Result<()> {
    for (id, slot) in edges.iter_mut().enumerate() {
        observe(geom.cancel)?;
        let edge = geom.skeleton.half_edge(2 * id).ok_or_else(invalid)?;
        let [a, b] = edge.endpoints;
        let x_order = geom.order_vertices(a, b, 0)?;
        let y_order = geom.order_vertices(a, b, 1)?;
        let x = if x_order == Greater { [b, a] } else { [a, b] };
        let y = if y_order == Greater { [b, a] } else { [a, b] };
        let mut y = y.map(|id| ProbeHeightSlot(HeightKey::Vertex(id)));
        let mut upper_arc = false;
        if let PrimitiveFragment::Arc { circle, .. } = carrier(geom.skeleton, edge.atom)? {
            if x_order == Equal {
                return Err(invalid());
            }
            upper_arc = x_order == Greater;
            if geom.compare(
                coordinate(geom.skeleton, x[0], 0)?.radical()?,
                rational(circle.h),
            )? != Greater
                && geom.compare(
                    coordinate(geom.skeleton, x[1], 0)?.radical()?,
                    rational(circle.h),
                )? != Less
            {
                let branch = if upper_arc {
                    QuadraticBranch::Positive
                } else {
                    QuadraticBranch::Negative
                };
                y[usize::from(upper_arc)] = ProbeHeightSlot(HeightKey::Extremum(edge.atom, branch));
            }
        }
        *slot = ProbeEdgeSlot { x, y, upper_arc };
    }
    Ok(())
}
