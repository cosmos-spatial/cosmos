use super::{
    capacity::overflow,
    input::ContourInput,
    order::fragment,
    point::EventPointSlot,
    storage::{
        EdgeCoverageSlot, EventCutSlot, EventEdge, EventSource, PointCoverageSlot, PointPosition,
        SourceDirection,
    },
};
use crate::{
    ArcDirection, PrimitiveFragment,
    overlap_preflight::{invalid, observe},
};
use cosmos_foundation::{CancellationToken, Result};

pub(super) struct Output<'b> {
    pub(super) edges: &'b mut [EventEdge],
    pub(super) point_sources: &'b mut [PointCoverageSlot],
    pub(super) edge_sources: &'b mut [EdgeCoverageSlot],
    pub(super) edge_count: usize,
    pub(super) point_source_count: usize,
    pub(super) edge_source_count: usize,
}

/// 每个原始出现仅沿其真实闭支撑遍历。每次步进交付一个点来源，且除终点外
/// 再交付一个开边来源。圆沿相邻周序步进，包括末秩到首秩；无未覆盖间隙扫描。
/// 第一份覆盖创建边、其余覆盖只连接到同一个边槽。空间和时间均与实际输出成正比。
pub(super) fn emit(
    contours: &[ContourInput<'_, '_, '_>],
    sources: &mut [EventSource],
    order: &[usize],
    points: &mut [EventPointSlot<'_, '_, '_, '_>],
    cuts: &mut [EventCutSlot],
    output: &mut Output<'_>,
    cancel: CancellationToken<'_>,
) -> Result<()> {
    use PointPosition::{End, Interior, Start};
    for (source_index, source) in sources.iter_mut().enumerate() {
        observe(cancel)?;
        let [start, end] = source.cuts;
        let forward = match fragment(contours, source) {
            PrimitiveFragment::Segment { .. } => start < end,
            PrimitiveFragment::Arc { direction, .. } => {
                matches!(direction, ArcDirection::Counterclockwise)
            }
        };
        source.direction = if forward {
            SourceDirection::Forward
        } else {
            SourceDirection::Reverse
        };
        let (mut cut, stop, first, last) = if forward {
            (start, end, Start, End)
        } else {
            (end, start, End, Start)
        };

        let mut position = first;
        loop {
            observe(cancel)?;
            let point = &mut points[order[cuts[cut].point]];
            output.add_point_source(point, source_index, position)?;

            if cut == stop {
                break;
            }
            let next = cuts[cut].next.ok_or_else(invalid)?;
            let next_point = cuts[next].point;
            output.add_edge_source(&mut cuts[cut], next_point, source_index)?;
            cut = next;
            position = if cut == stop { last } else { Interior };
        }
    }
    Ok(())
}

impl Output<'_> {
    fn add_point_source(
        &mut self,
        point: &mut EventPointSlot<'_, '_, '_, '_>,
        source: usize,
        position: PointPosition,
    ) -> Result<()> {
        let index = self.point_source_count;
        *self.point_sources.get_mut(index).ok_or_else(overflow)? = PointCoverageSlot {
            source,
            position,
            next: point.head,
        };
        point.head = Some(index);
        self.point_source_count += 1;
        Ok(())
    }

    fn add_edge_source(
        &mut self,
        cut: &mut EventCutSlot,
        next_point: usize,
        source: usize,
    ) -> Result<()> {
        let edge = match cut.edge {
            Some(edge) => &mut self.edges[edge],
            None => {
                let index = self.edge_count;
                let edge = self.edges.get_mut(index).ok_or_else(overflow)?;
                *edge = EventEdge {
                    carrier: cut.carrier,
                    endpoints: [cut.point, next_point],
                    head: None,
                };
                cut.edge = Some(index);
                self.edge_count += 1;
                edge
            }
        };

        let index = self.edge_source_count;
        *self.edge_sources.get_mut(index).ok_or_else(overflow)? = EdgeCoverageSlot {
            source,
            next: edge.head,
        };
        edge.head = Some(index);
        self.edge_source_count += 1;
        Ok(())
    }
}
