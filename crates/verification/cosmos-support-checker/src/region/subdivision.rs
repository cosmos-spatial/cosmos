use super::Geometry;
use crate::{
    error::{observe, rejected, require},
};
use cosmos_foundation::Result;
use cosmos_intersection::{
    CanonicalCarrier, PrimitiveFragment, RationalCircleInput, RefinedHalfEdgeView, SourceDirection,
    try_sort,
};
use cosmos_numeric::{QuadraticRef, RationalRef};
use core::cmp::Ordering::{self, Greater, Less};

impl<'s, 'a, 'n, 'd> Geometry<'_, 's, 'a, 'n, 'd, '_, '_> {
    pub(super) fn primitive(&self, atom: usize) -> Result<PrimitiveFragment<'a, 'n, 'd>> {
        let events = self.skeleton.rotation().events();
        let edge = events.edge(atom).ok_or_else(rejected)?;
        events
            .source_fragment(edge.carrier_source())
            .ok_or_else(rejected)
    }

    pub(super) fn half(&self, half: usize) -> Result<RefinedHalfEdgeView> {
        self.skeleton.half_edge(half).ok_or_else(rejected)
    }

    pub(super) fn germ(
        &self,
        half: usize,
    ) -> Result<(CanonicalCarrier<'a, 'n, 'd>, SourceDirection)> {
        let row = self.half(half)?;
        Ok((self.primitive(row.atom)?.into(), row.direction))
    }

    pub(super) fn against(
        &mut self,
        vertex: usize,
        axis: usize,
        value: &RationalRef<'_, '_>,
    ) -> Result<Ordering> {
        let point = self.skeleton.point(vertex).ok_or_else(rejected)?;
        self.numbers.predicates.scalars(point.radical(axis)?, (&QuadraticRef::rational(value)).into())
    }

    pub(super) fn axis(&mut self, a: usize, b: usize, axis: usize) -> Result<Ordering> {
        let a = self.skeleton.point(a).ok_or_else(rejected)?;
        let b = self.skeleton.point(b).ok_or_else(rejected)?;
        self.numbers.predicates.scalars(a.radical(axis)?, b.radical(axis)?)
    }
}

/// @brief 核对每条实际子边的区间、来源继承和水平极值切分，再检查精确顶点唯一性。
/// @pre 本批事件的几何与来源已独立验证。
/// @post 全部子链恰覆盖原子边，新增点只可能是所属弧的左右极值，开边处处 x 单调
/// 或为垂直线段。顶点序列按精确 (x,y) 排列供独立连通核验使用。
/// @complexity V 点、E 子边、J 来源，O((V log(V+1)+E+J)L³) 时间、O(V) 索引工作。
pub(super) fn verify(
    geom: &mut Geometry<'_, '_, '_, '_, '_, '_, '_>,
    order: &mut [u64],
) -> Result<()> {
    let s = geom.skeleton;
    let events = s.rotation().events();
    let original = events.point_count();
    require(original <= s.vertex_count() && s.half_edge_count() % 2 == 0)?;
    let mut edge_cursor = 0;
    for atom in 0..events.edge_count() {
        observe(geom.numbers.cancel)?;
        let range = s.subedges(atom).ok_or_else(rejected)?;
        require(
            range.start == edge_cursor
                && range.end > range.start
                && range.end <= s.half_edge_count() / 2,
        )?;
        let [start, end] = events.edge(atom).ok_or_else(rejected)?.endpoints();
        let primitive = geom.primitive(atom)?;
        let mut from = start;
        for edge in range.clone() {
            observe(geom.numbers.cancel)?;
            let forward = geom.half(2 * edge)?;
            let backward = geom.half(2 * edge + 1)?;
            let [a, b] = forward.endpoints;
            require(a == from && a != b && b < s.vertex_count())?;
            require(forward.atom == atom && backward.atom == atom && backward.endpoints == [b, a])?;
            require(
                forward.direction == SourceDirection::Forward
                    && backward.direction == SourceDirection::Reverse,
            )?;
            require(forward.twin == 2 * edge + 1 && backward.twin == 2 * edge)?;
            let internal = edge + 1 < range.end;
            require(if internal { b >= original } else { b == end })?;
            match primitive {
                PrimitiveFragment::Segment { .. } => require(!internal)?,
                PrimitiveFragment::Arc { circle, .. } => {
                    verify_arc(geom, circle, [start, end], [a, b], internal)?
                }
            }
            verify_sources(geom, atom, edge)?;
            from = b;
        }
        edge_cursor = range.end;
    }
    require(edge_cursor == s.half_edge_count() / 2)?;
    for (id, slot) in order.iter_mut().enumerate() {
        observe(geom.numbers.cancel)?;
        *slot = id as u64;
    }
    try_sort(order, |&a, &b| point_order(geom, a as usize, b as usize))?;
    for pair in order.windows(2) {
        require(point_order(geom, pair[0] as usize, pair[1] as usize)? == Less)?;
    }
    Ok(())
}

fn point_order(
    geom: &mut Geometry<'_, '_, '_, '_, '_, '_, '_>,
    a: usize,
    b: usize,
) -> Result<Ordering> {
    observe(geom.numbers.cancel)?;
    let (p, q) = (
        geom.skeleton.point(a).ok_or_else(rejected)?,
        geom.skeleton.point(b).ok_or_else(rejected)?,
    );
    geom.numbers.predicates.refined_points(&p, &q)
}

fn verify_arc(
    geom: &mut Geometry<'_, '_, '_, '_, '_, '_, '_>,
    circle: RationalCircleInput<'_, '_, '_>,
    [start, end]: [usize; 2],
    [from, to]: [usize; 2],
    internal: bool,
) -> Result<()> {
    let s = geom.skeleton;
    let [p, q, a, b] = [start, end, from, to].map(|id| s.point(id).ok_or_else(rejected));
    let (p, q, a, b) = (p?, q?, a?, b?);
    let predicates = &mut geom.numbers.predicates;
    require(predicates.refined_point_membership(&b, CanonicalCarrier::Circle(circle))?)?;
    if internal {
        require(predicates.refined_horizontal_extreme(&b, circle)?.is_some())?;
    }
    require(predicates.refined_circle_after(&p, &a, &b, circle)? == Less)?;
    require(predicates.refined_circle_after(&p, &b, &q, circle)? != Greater)?;
    let ay = geom.against(from, 1, circle.k)?;
    let by = geom.against(to, 1, circle.k)?;
    // CCW 上半圆向西、下半圆向东。严格横序与半平面同时成立，才没有遗漏内部极值。
    let x = geom.axis(from, to, 0)?;
    require(
        (ay != Less && by != Less && x == Greater) || (ay != Greater && by != Greater && x == Less),
    )
}

fn verify_sources(
    geom: &Geometry<'_, '_, '_, '_, '_, '_, '_>,
    atom: usize,
    edge: usize,
) -> Result<()> {
    let events = geom.skeleton.rotation().events();
    for half in [2 * edge, 2 * edge + 1] {
        let mut actual = geom.skeleton.sources(half).ok_or_else(rejected)?;
        for (source, signed) in events.edge_sources(atom).ok_or_else(rejected)? {
            observe(geom.numbers.cancel)?;
            let direction = if half % 2 == 0 {
                signed
            } else {
                reverse(signed)
            };
            require(actual.next() == Some((source, direction)))?;
        }
        require(actual.next().is_none())?;
    }
    Ok(())
}

fn reverse(direction: SourceDirection) -> SourceDirection {
    match direction {
        SourceDirection::Forward => SourceDirection::Reverse,
        SourceDirection::Reverse => SourceDirection::Forward,
    }
}
