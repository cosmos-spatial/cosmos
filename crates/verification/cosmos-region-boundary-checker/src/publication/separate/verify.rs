use super::{
    bounds::Separation, compare::Keys, directory::{Directory, Origin},
    super::{PublishedRegionEdge, RegionPoint, payload::Payload},
};
use crate::error::{observe, rejected, require};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_region_boundary::RegionComponentKind;
use core::cmp::Ordering;

/// @brief 从实际冻结结果重读点、边、游走与分量，绑定严格分离的真实两来源。
/// @post 每层号映射双向互逆且覆盖全部源。实际几何字保持，跨侧相邻使用真实键核序。
/// @complexity O(N+L) 扫描和 O(N) 次受控键比较。N 为目录和成员数，L 为幅值字数。
pub(super) fn check(
    data: &Payload<'_>, separation: &Separation<'_>, maps: &Directory<'_>,
    keys: &mut Keys<'_, '_>, cancel: CancellationToken<'_>,
) -> Result<()> {
    data.verify_directory()?;
    let source = separation.sources();
    require(data.shape.points == maps.points.origins().len() && data.shape.edges == maps.edges.origins().len()
        && data.shape.walks == maps.walks.origins().len() && data.shape.components == data.shape.walks + 1)?;
    check_points(data, source, maps, keys, cancel)?;
    check_edges(data, source, maps, keys, cancel)?;
    check_faces(data, source, maps, cancel)
}

fn check_points(
    data: &Payload<'_>, source: &[Payload<'_>; 2], maps: &Directory<'_>, keys: &mut Keys<'_, '_>,
    cancel: CancellationToken<'_>,
) -> Result<()> {
    let mut last: Option<(Origin, RegionPoint<'_>)> = None;
    for (stable, &origin) in maps.points.origins().iter().enumerate() {
        observe(cancel)?;
        let Origin { side, index } = origin;
        require(maps.points.number(origin)? == stable)?;
        let expected = source[side].raw_record(index)?;
        require_same(data.raw_record(stable)?, expected, cancel)?;
        let checked = data.point(stable)?;
        if let Some((earlier, previous)) = last {
            if earlier.side == side {
                require(earlier.index < index)?;
            } else {
                require(keys.points(previous, checked)? == Ordering::Less)?;
            }
        }
        last = Some((origin, checked));
    }
    Ok(())
}

fn check_edges(
    data: &Payload<'_>, source: &[Payload<'_>; 2], maps: &Directory<'_>, keys: &mut Keys<'_, '_>,
    cancel: CancellationToken<'_>,
) -> Result<()> {
    let mut last: Option<(Origin, PublishedRegionEdge<'_>)> = None;
    for (stable, &origin) in maps.edges.origins().iter().enumerate() {
        observe(cancel)?;
        let Origin { side, index } = origin;
        require(maps.edges.number(origin)? == stable)?;
        let input = &source[side];
        let expected = input.edge(index)?;
        let actual = data.edge(stable)?;
        let edge_word = |point| maps.points.number(Origin { side, index: point });
        let expected_walk = maps.walks.number(Origin { side, index: expected.walk })?;
        let expected_next = maps.edges.number(Origin { side, index: expected.successor })?;
        require(actual.endpoints == [edge_word(expected.endpoints[0])?, edge_word(expected.endpoints[1])?]
            && actual.walk == expected_walk && actual.successor == expected_next
            && actual.left_component == expected_walk + 1 && actual.right_component == 0
            && expected.left_component == expected.walk + 1 && expected.right_component == 0)?;
        let expected_curve = input.raw_record(input.shape.points + index)?.get(6..).ok_or_else(rejected)?;
        let actual_curve = data.raw_record(data.shape.points + stable)?.get(6..).ok_or_else(rejected)?;
        require_same(actual_curve, expected_curve, cancel)?;
        if let Some((earlier, previous)) = last {
            if earlier.side == side {
                require(earlier.index < index)?;
            } else {
                let endpoints = [previous.endpoints, actual.endpoints];
                require(keys.edges([&previous, &actual], endpoints)? == Ordering::Less)?;
            }
        }
        last = Some((origin, actual));
    }
    Ok(())
}

fn check_faces(
    data: &Payload<'_>, source: &[Payload<'_>; 2], maps: &Directory<'_>, cancel: CancellationToken<'_>,
) -> Result<()> {
    let exterior = data.component(0)?;
    require(exterior.kind == RegionComponentKind::Exterior && exterior.member_count() == data.shape.edges)?;
    for (expected, actual) in exterior.members().enumerate() {
        observe(cancel)?;
        require(actual == expected)?;
    }
    let mut last = None;
    for (id, &origin) in maps.walks.origins().iter().enumerate() {
        observe(cancel)?;
        let Origin { side, index } = origin;
        require(maps.walks.number(origin)? == id)?;
        let input = &source[side];
        let expected = input.walk(index)?;
        let actual = data.walk(id)?;
        require(expected.edge_count() == actual.edge_count() && actual.left_component == id + 1)?;
        let first = actual.edge(0).ok_or_else(rejected)?;
        require(last.is_none_or(|prior| prior < first))?;
        last = Some(first);
        for (actual, expected) in actual.edges().zip(expected.edges()) {
            observe(cancel)?;
            require(actual == maps.edges.number(Origin { side, index: expected })? && first <= actual)?;
        }
        let inside = data.component(id + 1)?;
        require(inside.kind == RegionComponentKind::Interior && inside.member_count() == 1 && inside.member(0) == Some(id))?;
    }
    observe(cancel)
}

fn require_same(actual: &[u32], expected: &[u32], cancel: CancellationToken<'_>) -> Result<()> {
    require(actual.len() == expected.len())?;
    for (a, b) in actual.chunks(256).zip(expected.chunks(256)) {
        observe(cancel)?;
        require(a == b)?;
    }
    Ok(())
}
