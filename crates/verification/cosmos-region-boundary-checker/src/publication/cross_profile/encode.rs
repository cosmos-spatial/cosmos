use crate::{error::{observe, rejected, require}, publication::{encode::Writer, shape::Shape, window::layout::{coordinate_words, rational}}};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_region_boundary::cross_profile::{Curve, NumberedBoundary};

/// @brief 将候选的稳定目录写入正式自持区域格式。
/// @complexity 结果记录、归属成员与实际有理幅值字数上的线性工作，固定额外控制。
pub(in crate::publication) fn write(
    boundary: &NumberedBoundary<'_>, interiors: usize, shape: Shape, output: Option<&mut [u32]>,
    cancel: CancellationToken<'_>,
) -> Result<usize> {
    let mut writer = Writer::new(output, shape.records, cancel);
    for p in 0..shape.points {
        writer.begin_record()?;
        for value in boundary.point(p).coordinates().ok_or_else(rejected)? { coordinate_words(&mut writer, value)?; }
    }
    for (edge, geometry) in boundary.edges.iter().zip(boundary.geometry.iter()) {
        writer.begin_record()?;
        for value in [edge.endpoints[0], edge.endpoints[1], edge.walk, edge.next, edge.left, edge.right] { writer.word(value)?; }
        let (tag, values) = match geometry.curve {
            Curve::Line(values) => (0, values),
            Curve::Circle(values) => (if geometry.clockwise { 1 } else { 2 }, values),
        };
        writer.word(tag)?;
        for coefficient in values { rational(&mut writer, coefficient)?; }
    }
    for walk in boundary.walks {
        writer.begin_record()?;
        writer.word(walk.left)?;
        writer.word(walk.count)?;
        let mut next = walk.first;
        for _ in 0..walk.count {
            observe(cancel)?;
            writer.word(next)?;
            next = boundary.edges[next].next;
        }
    }
    for (i, component) in boundary.components.iter().enumerate() {
        writer.begin_record()?;
        writer.word(if i == 0 { 0 } else if i <= interiors { 1 } else { 2 })?;
        writer.word(component.count)?;
        for &member in &boundary.members[component.first..component.first + component.count] {
            observe(cancel)?;
            writer.word(member)?;
        }
    }
    let (records, words) = writer.finish()?;
    require(records == shape.records)?;
    Ok(words)
}
