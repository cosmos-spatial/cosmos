use super::{directory::{Directory, Origin, remap_endpoints}, super::{encode::Writer, payload::Payload, shape::Shape}};
use crate::error::{observe, rejected, require};
use cosmos_foundation::{CancellationToken, Result};

/// @brief 保持实际源记录的精确几何，只写新的目录号和拓扑引用。
/// @complexity N 为记录和成员总数，L 为真实幅值字数，O(N+L) 时间与常量控制。
pub(super) fn write(
    sources: &[Payload<'_>; 2], maps: &Directory<'_>, shape: Shape,
    output: Option<&mut [u32]>, cancel: CancellationToken<'_>,
) -> Result<usize> {
    let mut writer = Writer::new(output, shape.records, cancel);
    for &Origin { side, index } in maps.points.origins() {
        writer.begin_record()?;
        writer.limbs(sources[side].raw_record(index)?)?;
    }
    for &Origin { side, index } in maps.edges.origins() {
        writer.begin_record()?;
        let input = &sources[side];
        let edge = input.edge(index)?;
        let [a, b] = remap_endpoints(&maps.points, side, edge.endpoints)?;
        let walk = maps.walks.number(Origin { side, index: edge.walk })?;
        let successor = maps.edges.number(Origin { side, index: edge.successor })?;
        for value in [a, b, walk, successor, walk + 1, 0] {
            writer.word(value)?;
        }
        let stored = input.raw_record(input.shape.points + index)?;
        writer.limbs(stored.get(6..).ok_or_else(rejected)?)?;
    }
    for (id, &Origin { side, index }) in maps.walks.origins().iter().enumerate() {
        writer.begin_record()?;
        let walk = sources[side].walk(index)?;
        writer.word(id + 1)?;
        writer.word(walk.edge_count())?;
        for edge in walk.edges() {
            observe(cancel)?;
            writer.word(maps.edges.number(Origin { side, index: edge })?)?;
        }
    }
    writer.begin_record()?;
    writer.word(0)?;
    writer.word(shape.edges)?;
    for edge in 0..shape.edges {
        observe(cancel)?;
        writer.word(edge)?;
    }
    for walk in 0..shape.walks {
        writer.begin_record()?;
        for value in [1, 1, walk] {
            writer.word(value)?;
        }
    }
    let (records, words) = writer.finish()?;
    require(records == shape.records)?;
    Ok(words)
}
