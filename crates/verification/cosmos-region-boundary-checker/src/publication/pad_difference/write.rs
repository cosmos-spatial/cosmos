use super::{
    directory::{Directory, map_points, oriented_edge}, order::Origin, plan::Plan,
    super::{encode::Writer, payload::Payload, shape::Shape},
};
use crate::error::{observe, rejected, require};
use cosmos_foundation::{CancellationToken, Result};

/// 写出实际冻结来源的原幅值。独占结果切片中只改号表，以及钻孔端点顺序和旋向。
pub(super) fn encode(
    sources: &[Payload<'_>; 2], plan: &Plan<'_, '_>, maps: &Directory<'_>, shape: Shape,
    output: Option<&mut [u32]>, cancel: CancellationToken<'_>,
) -> Result<usize> {
    let mut writer = Writer::new(output, shape.records, cancel);
    for &Origin { side, id } in maps.points.origins.as_slice() {
        writer.begin_record()?;
        writer.limbs(sources[side].raw_record(id)?)?;
    }
    for &origin @ Origin { side, id } in maps.edges.origins.as_slice() {
        writer.begin_record()?;
        let edge = oriented_edge(sources, origin)?;
        let [a, b] = map_points(&maps.points, side, edge.endpoints)?;
        let walk = maps.walks.stable(side, edge.walk)?;
        let successor = maps.edges.stable(side, edge.successor)?;
        let left = maps.left(plan, side, edge.walk)?;
        let right = if side == 0 { 0 } else { maps.hole.as_slice()[edge.walk] };
        for value in [a, b, walk, successor, left, right, if side == 0 { 2 } else { 1 }] {
            writer.word(value)?;
        }
        let source = &sources[side];
        let raw = source.raw_record(source.shape.points + id)?;
        writer.limbs(raw.get(7..).ok_or_else(rejected)?)?;
    }
    for &Origin { side, id } in maps.walks.origins.as_slice() {
        writer.begin_record()?;
        let [a, b] = sorted_edges(maps, plan, side, id)?;
        for value in [maps.left(plan, side, id)?, 2, a, b] { writer.word(value)?; }
    }
    writer.begin_record()?;
    writer.word(0)?;
    writer.word(plan.materials * 2)?;
    for (stable, origin) in maps.edges.origins.as_slice().iter().enumerate() {
        observe(cancel)?;
        if origin.side == 0 { writer.word(stable)?; }
    }
    let mut members = maps.members.as_slice();
    for component in 1..=plan.materials {
        writer.begin_record()?;
        let range = members.partition_point(|m| m[0] == component);
        writer.word(1)?;
        writer.word(range)?;
        for &[_, walk] in &members[..range] {
            observe(cancel)?;
            writer.word(walk)?;
        }
        members = &members[range..];
    }
    require(members.is_empty())?;
    for origin in maps.walks.origins.as_slice() {
        observe(cancel)?;
        if origin.side == 1 {
            writer.begin_record()?;
            let [a, b] = sorted_edges(maps, plan, 1, origin.id)?;
            for value in [2, 2, a, b] { writer.word(value)?; }
        }
    }
    let (records, words) = writer.finish()?;
    require(records == shape.records)?;
    Ok(words)
}

fn sorted_edges(maps: &Directory<'_>, plan: &Plan<'_, '_>, side: usize, walk: usize) -> Result<[usize; 2]> {
    let [a, b] = plan.layers[side].get(walk)?.edges;
    let [a, b] = [maps.edges.stable(side, a)?, maps.edges.stable(side, b)?];
    Ok([a.min(b), a.max(b)])
}
