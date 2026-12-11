use super::{
    draft::source_edges, number::Maps, qualification::Cut,
    super::{circle::Circle, verify::{check_order, same}},
};
use crate::{error::{observe, rejected, require}, publication::{payload::Payload, separate::compare::{Keys, terms}}};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::ArcDirection::Counterclockwise;
use cosmos_region_boundary::RegionComponentKind::{Exterior, Interior};

/// @brief 独立从实际冻结记录验证四弧开口。
/// 两个相异 O 点均满足 P 与 D1 的双圆方程，故穷尽这对原载体的全部真交点。
/// 以实际点的词典序及各自中心轴确认 O± 和 I±。I 还必须与同一右并壳的实际端点一致。
/// D0 严格位于 P 内保证 D1 上的 I 区间严格含于 O 区间。依据此轴序检查四条有向
/// 弧，实际源系数、后继、游走、材料侧与唯一外部分量均逐项绑定。
pub(super) fn check(
    result: &Payload<'_>, sources: &[Payload<'_>; 2], cuts: &[Cut], maps: &Maps<'_>,
    keys: &mut Keys<'_, '_>, cancel: CancellationToken<'_>,
) -> Result<()> {
    result.verify_directory()?;
    check_order(result, keys, cancel)?;
    let exterior = result.component(0)?;
    require(exterior.kind == Exterior && exterior.member_count() == result.shape.edges)?;
    for (i, edge) in exterior.members().enumerate() {
        observe(cancel)?;
        require(i == edge)?;
    }
    for (group, &cut) in cuts.iter().enumerate() {
        observe(cancel)?;
        let base = 4 * group;
        let stable = |i| maps.points.stable(0, base + i);
        let [o_plus, o_minus, i_minus, i_plus] = [stable(0)?, stable(1)?, stable(2)?, stable(3)?];
        let [p, d0, d1] = source_edges(sources, cut)?;
        let [Some(cp), Some(c0), Some(c1)] = [p.geometry, d0.geometry, d1.geometry].map(Circle::read)
            else { return Err(rejected()); };
        require(matches!(p.geometry, crate::PublishedRegionGeometry::Arc { direction: Counterclockwise, .. })
            && matches!(d0.geometry, crate::PublishedRegionGeometry::Arc { direction: Counterclockwise, .. })
            && matches!(d1.geometry, crate::PublishedRegionGeometry::Arc { direction: Counterclockwise, .. })
            && d0.walk == d1.walk && d0.endpoints == [d1.endpoints[1], d1.endpoints[0]])?;
        require(o_plus != o_minus && cp.arc_exterior(c1, o_plus < o_minus) == Some(true))?;
        require(i_plus != i_minus && c0.arc_exterior(c1, i_plus < i_minus) == Some(true))?;
        for point in [o_plus, o_minus] {
            let actual = result.point(point)?;
            require(keys.on_circle(actual, terms(p.geometry))? && keys.on_circle(actual, terms(d1.geometry))?)?;
        }
        for (actual, original) in [i_plus, i_minus].into_iter().zip(d0.endpoints) {
            same(result.raw_record(actual)?, sources[1].raw_record(original)?, cancel)?;
        }

        let edge = |slot| maps.edges.stable(0, base + slot);
        let [a, b, c, d] = [edge(0)?, edge(1)?, edge(2)?, edge(3)?];
        let walk = maps.walks.stable(0, group)?;
        let rows = [
            (a, [o_plus, o_minus], b, 2, 0, cut.pad),
            (b, [o_minus, i_minus], c, 1, 1, cut.drills[1]),
            (c, [i_minus, i_plus], d, 1, 1, cut.drills[0]),
            (d, [i_plus, o_plus], a, 1, 1, cut.drills[1]),
        ];
        for (id, ends, next, direction, side, original) in rows {
            observe(cancel)?;
            let actual = result.edge(id)?;
            require(actual.endpoints == ends && ends[0] != ends[1] && actual.successor == next && actual.walk == walk
                && actual.left_component == walk + 1 && actual.right_component == 0)?;
            let bytes = result.raw_record(result.shape.points + id)?;
            require(bytes.get(6) == Some(&direction))?;
            let source = &sources[side];
            same(bytes.get(7..).ok_or_else(rejected)?,
                source.raw_record(source.shape.points + original)?.get(7..).ok_or_else(rejected)?, cancel)?;
        }
        let material = result.component(walk + 1)?;
        require(material.kind == Interior && material.member_count() == 1 && material.member(0) == Some(walk))?;
        let trail = result.walk(walk)?;
        require(trail.edge_count() == 4 && trail.left_component == walk + 1)?;
        let mut next = a.min(b).min(c).min(d);
        for id in trail.edges() {
            observe(cancel)?;
            require(id == next)?;
            next = result.edge(id)?.successor;
        }
    }
    Ok(())
}
