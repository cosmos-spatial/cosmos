use super::{draft::{Draft, write_rats}, number::{Maps, cycle}, super::super::{encode::Writer, separate::compare::terms, shape::Shape}};
use crate::error::{observe, require};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::ArcDirection::Counterclockwise;
use crate::PublishedRegionGeometry;

pub(super) fn encode(
    draft: &Draft<'_, '_, '_>, maps: &Maps<'_>, shape: Shape, target: Option<&mut [u32]>, cancel: CancellationToken<'_>,
) -> Result<usize> {
    let mut writer = Writer::new(target, shape.records, cancel);
    for row in maps.points.origins.as_slice() {
        writer.begin_record()?;
        writer.limbs(draft.raw_point(row.id)?)?;
    }
    for row in maps.edges.origins.as_slice() {
        let edge = draft.edge(row.id)?;
        let [a, b] = edge.endpoints;
        let walk = maps.walks.stable(0, edge.walk)?;
        let direction = if matches!(edge.geometry, PublishedRegionGeometry::Arc { direction: Counterclockwise, .. }) { 2 } else { 1 };
        writer.begin_record()?;
        for value in [maps.points.stable(0, a)?, maps.points.stable(0, b)?, walk,
            maps.edges.stable(0, edge.successor)?, walk + 1, 0, direction] {
            writer.word(value)?;
        }
        write_rats(&mut writer, terms(edge.geometry))?;
    }
    for (id, row) in maps.walks.origins.as_slice().iter().enumerate() {
        writer.begin_record()?;
        writer.word(id + 1)?;
        writer.word(4)?;
        for value in cycle(&maps.edges, row.id)? { writer.word(value)?; }
    }
    writer.begin_record()?;
    writer.word(0)?;
    writer.word(shape.edges)?;
    for edge in 0..shape.edges { observe(cancel)?; writer.word(edge)?; }
    for id in 0..shape.walks {
        writer.begin_record()?;
        for value in [1, 1, id] { writer.word(value)?; }
    }
    let (records, count) = writer.finish()?;
    require(records == shape.records)?;
    Ok(count)
}
