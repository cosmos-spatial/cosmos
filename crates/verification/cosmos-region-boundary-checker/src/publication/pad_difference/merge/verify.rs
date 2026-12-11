use super::{maps::Maps, super::verify::{check_order, same}};
use crate::{
    error::{observe, rejected, require},
    publication::{payload::Payload, separate::{compare::Keys, directory::Origin}},
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_region_boundary::RegionComponentKind::{Exterior, Hole, Interior};

/// @brief 对照两份已核冻结的子结果验证实际新冻结载荷。
/// 所有原点、边、后继、游走、内侧及有界孔的成员均保留。唯有无界外部共享同一号。
/// @complexity O(N+J+L) 字和记录读取，另有 O(N) 次精确键比较。
pub(super) fn verify(
    result: &Payload<'_>, sources: &[Payload<'_>; 2], maps: &Maps<'_>, keys: &mut Keys<'_, '_>,
    cancel: CancellationToken<'_>,
) -> Result<()> {
    result.verify_directory()?;
    let exterior = result.component(0)?;
    require(exterior.kind == Exterior)?;
    let mut exterior_edges = exterior.members();
    let directory = &maps.boundary;
    for (i, &origin) in directory.points.origins().iter().enumerate() {
        observe(cancel)?;
        require(directory.points.number(origin)? == i)?;
        same(result.raw_record(i)?, sources[origin.side].raw_record(origin.index)?, cancel)?;
    }
    for (i, &origin @ Origin { side, index }) in directory.edges.origins().iter().enumerate() {
        observe(cancel)?;
        let source = &sources[side];
        let edge = source.edge(index)?;
        let actual = result.edge(i)?;
        require(directory.edges.number(origin)? == i)?;
        let [a, b] = edge.endpoints.map(|index| directory.points.number(Origin { side, index }));
        require(actual.endpoints == [a?, b?] && actual.walk == directory.walks.number(Origin { side, index: edge.walk })?
            && actual.successor == directory.edges.number(Origin { side, index: edge.successor })?
            && actual.left_component == maps.component(side, edge.left_component)?
            && actual.right_component == maps.component(side, edge.right_component)?)?;
        if edge.right_component == 0 { require(exterior_edges.next() == Some(i))?; }
        let from = source.raw_record(source.shape.points + index)?.get(6..).ok_or_else(rejected)?;
        let to = result.raw_record(result.shape.points + i)?.get(6..).ok_or_else(rejected)?;
        same(to, from, cancel)?;
    }
    require(exterior_edges.next().is_none())?;
    for (i, &origin @ Origin { side, index }) in directory.walks.origins().iter().enumerate() {
        observe(cancel)?;
        let source = sources[side].walk(index)?;
        let actual = result.walk(i)?;
        require(directory.walks.number(origin)? == i && source.edge_count() == actual.edge_count()
            && actual.left_component == maps.component(side, source.left_component)?)?;
        for (from, to) in source.edges().zip(actual.edges()) {
            observe(cancel)?;
            require(to == directory.edges.number(Origin { side, index: from })?)?;
        }
    }
    let mut previous = None;
    for (i, &Origin { side, index }) in maps.components.origins().iter().enumerate() {
        observe(cancel)?;
        let component = sources[side].component(index + 1)?;
        let actual = result.component(i + 1)?;
        require(maps.component(side, index + 1)? == i + 1 && component.kind == actual.kind
            && component.member_count() == actual.member_count())?;
        let (tag, members) = match actual.kind {
            Exterior => return Err(rejected()),
            Interior => (0u8, &directory.walks),
            Hole => (1, &directory.edges),
        };
        let rank = (tag, actual.member(0).ok_or_else(rejected)?);
        require(previous.is_none_or(|prior| prior < rank))?;
        previous = Some(rank);
        for (from, to) in component.members().zip(actual.members()) {
            observe(cancel)?;
            require(to == members.number(Origin { side, index: from })?)?;
        }
    }
    check_order(result, keys, cancel)
}
