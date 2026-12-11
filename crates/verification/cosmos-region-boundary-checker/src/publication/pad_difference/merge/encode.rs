use super::maps::Maps;
use crate::{
    error::{capacity_error, observe, rejected, require},
    publication::{encode::Writer, payload::Payload, separate::directory::{Origin, remap_endpoints}, shape::Shape},
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_region_boundary::RegionComponentKind::{Exterior, Hole, Interior};

/// @brief 顺序写出两源幅值与归并后的编号，沿用源实际材料与孔的成员。
/// @complexity N 个记录、J 个成员、L 个幅值字，时间 O(N+J+L)，额外控制 O(1)。
pub(super) fn encode(
    sources: &[Payload<'_>; 2], maps: &Maps<'_>, shape: Shape, target: Option<&mut [u32]>,
    cancel: CancellationToken<'_>,
) -> Result<usize> {
    let mut writer = Writer::new(target, shape.records, cancel);
    let edges = &maps.boundary.edges;
    let walks = &maps.boundary.walks;
    for &Origin { side, index } in maps.boundary.points.origins() {
        writer.begin_record()?;
        writer.limbs(sources[side].raw_record(index)?)?;
    }
    for &Origin { side, index } in edges.origins() {
        let source = &sources[side];
        let part = source.edge(index)?;
        let [a, b] = remap_endpoints(&maps.boundary.points, side, part.endpoints)?;
        let walk = walks.number(Origin { side, index: part.walk })?;
        let successor = edges.number(Origin { side, index: part.successor })?;
        writer.begin_record()?;
        for word in [a, b, walk, successor, maps.component(side, part.left_component)?,
            maps.component(side, part.right_component)?] {
            writer.word(word)?;
        }
        writer.limbs(source.raw_record(source.shape.points + index)?.get(6..).ok_or_else(rejected)?)?;
    }
    for &Origin { side, index } in walks.origins() {
        let walk = sources[side].walk(index)?;
        writer.begin_record()?;
        writer.word(maps.component(side, walk.left_component)?)?;
        writer.word(walk.edge_count())?;
        for index in walk.edges() {
            observe(cancel)?;
            writer.word(edges.number(Origin { side, index })?)?;
        }
    }

    writer.begin_record()?;
    let [a, b] = sources.each_ref().map(|source| source.component(0));
    writer.word(0)?;
    writer.word(a?.member_count().checked_add(b?.member_count()).ok_or_else(capacity_error)?)?;
    for (stable, &Origin { side, index }) in edges.origins().iter().enumerate() {
        observe(cancel)?;
        if sources[side].edge(index)?.right_component == 0 { writer.word(stable)?; }
    }
    for &Origin { side, index } in maps.components.origins() {
        let component = sources[side].component(index + 1)?;
        let (kind, directory) = match component.kind {
            Interior => (1, walks),
            Hole => (2, edges),
            Exterior => return Err(rejected()),
        };
        writer.begin_record()?;
        writer.word(kind)?;
        writer.word(component.member_count())?;
        for index in component.members() {
            observe(cancel)?;
            writer.word(directory.number(Origin { side, index })?)?;
        }
    }
    let (records, words) = writer.finish()?;
    require(records == shape.records)?;
    Ok(words)
}
