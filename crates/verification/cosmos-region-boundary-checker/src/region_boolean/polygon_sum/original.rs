use super::{
    adapt::with_lines,
    blocks::{cross, vertex},
    control::{input_cancel, shape_mismatch},
};
use crate::{
    error::{observe, rejected},
    region_boolean::{Execution, SegmentsOnly},
};
use cosmos_foundation::{CancellationToken, ErrorCode, Result};
use cosmos_intersection::{ArrangementMaterialStorage, EventMerge, PointPosition};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use cosmos_support_checker::{RegionOwnership, with_complete_contour_events};
use cosmos_triangulation_checker::CdtInput;

/// @brief 验证过滤前完整原形。各环只出现自己的真实相邻端点，全部原边无交叉或重叠；
/// 真面严格成员 0/1 再约束孔内外。没有发布原形或删孔后的临时成品。
pub(super) fn verify(
    input: CdtInput<'_>,
    count: usize,
    ledger: &ResourceLedger,
    cancel: CancellationToken<'_>,
    before_embedding: impl FnOnce(),
) -> Result<()> {
    verify_raw(input, count, ledger, cancel, before_embedding).map_err(input_cancel)
}

fn verify_raw(
    input: CdtInput<'_>,
    count: usize,
    ledger: &ResourceLedger,
    cancel: CancellationToken<'_>,
    before_embedding: impl FnOnce(),
) -> Result<()> {
    let mut vertices = BudgetedScratch::try_allocate(ledger, count)?;
    let mut ends = BudgetedScratch::try_allocate(ledger, input.holes.len() + 1)?;
    for (index, ring) in input.rings().enumerate() {
        observe(cancel)?;
        let mut area = 0;
        let mut previous = *ring.last().ok_or_else(shape_mismatch)?;
        for &point in ring {
            observe(cancel)?;
            if previous == point {
                return Err(shape_mismatch());
            }
            area += cross(vertex(previous), vertex(point));
            previous = point;
        }
        if area == 0 {
            return Err(shape_mismatch());
        }
        let reverse = (area > 0) != (index == 0);
        for j in 0..ring.len() {
            observe(cancel)?;
            vertices.push(vertex(ring[if reverse { ring.len() - 1 - j } else { j }]))?;
        }
        ends.push(vertices.as_slice().len())?;
    }
    let execution = Execution {
        ledger,
        cancel,
        domain: SegmentsOnly,
    };
    with_lines(
        vertices.as_slice(),
        ends.as_slice(),
        ledger,
        cancel,
        |contours, widths| {
            with_complete_contour_events(contours, count, widths, ledger, cancel, |complete| {
                before_embedding();
                execution.arrange(complete, contours, |faces, embedding| {
                    check_cycles(embedding.events(), count, cancel)?;
                    let owners = execution.slots::<usize>(contours.len())?;
                    let plan = faces.material_capacity()?;
                    let mut deltas = execution.slots(plan.atom_slots())?;
                    let mut members = execution.slots(plan.face_slots())?;
                    let mut queue = execution.slots(plan.face_slots())?;
                    let material = faces
                        .material_for_input(
                            owners.as_slice(),
                            1,
                            0,
                            ArrangementMaterialStorage {
                                atom_deltas: deltas.as_mut_slice(),
                                members: members.as_mut_slice(),
                                queue: queue.as_mut_slice(),
                            },
                            cancel,
                        )
                        .map_err(|error| {
                            if error.code == ErrorCode::CandidateRejected {
                                shape_mismatch()
                            } else {
                                error
                            }
                        })?;
                    execution.check_input(
                        &material,
                        embedding,
                        RegionOwnership {
                            contour_owners: owners.as_slice(),
                            input_count: 1,
                            input: 0,
                        },
                    )?;
                    Ok(())
                })
            })
        },
    )
}

fn check_cycles(
    events: &EventMerge<'_, '_, '_, '_, '_>,
    count: usize,
    cancel: CancellationToken<'_>,
) -> Result<()> {
    if events.point_count() != count
        || events.edge_count() != count
        || events.source_count() != count
    {
        return Err(shape_mismatch());
    }
    for id in 0..count {
        observe(cancel)?;
        let mut sources = events.point_sources(id).ok_or_else(rejected)?;
        let Some(first) = sources.next() else {
            return Err(shape_mismatch());
        };
        let Some(second) = sources.next() else {
            return Err(shape_mismatch());
        };
        let (before, after) = match [first, second] {
            [(a, PointPosition::End), (b, PointPosition::Start)]
            | [(b, PointPosition::Start), (a, PointPosition::End)] => (a, b),
            _ => return Err(shape_mismatch()),
        };
        let incoming = events.source(before).ok_or_else(rejected)?;
        let outgoing = events.source(after).ok_or_else(rejected)?;
        if sources.next().is_some()
            || incoming.contour() != outgoing.contour()
            || incoming.next() != Some(after)
            || outgoing.previous() != Some(before)
        {
            return Err(shape_mismatch());
        }
        let mut covering = events.edge_sources(id).ok_or_else(rejected)?;
        if covering.next().is_none() || covering.next().is_some() {
            return Err(shape_mismatch());
        }
    }
    Ok(())
}
