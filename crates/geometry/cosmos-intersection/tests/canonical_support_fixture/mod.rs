use crate::event_merge_support::{
    Scalar, overlap::{assert_point, segment::common::view},
};
use crate::fragment_candidates_support::with_measured_candidates;
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::*;

pub fn with_complete(
    contours: &[ContourInput<'_, '_, '_>],
    check: impl FnOnce(&CompleteEventMerge<'_, '_, '_, '_, '_>),
) {
    let token = CancellationToken::empty();
    with_measured_candidates(contours, token, |batch| {
        let cap = batch.merge_capacity().unwrap();
        let mut sources = vec![EventSource::default(); cap.source_slots()];
        let mut points: Vec<_> = (0..cap.point_slots()).map(|_| EventPointSlot::default()).collect();
        let mut order = vec![usize::MAX; cap.order_slots()];
        let mut edges = vec![EventEdge::default(); cap.edge_slots()];
        let mut point_sources = vec![PointCoverageSlot::default(); 128];
        let mut edge_sources = vec![EdgeCoverageSlot::default(); 128];
        let mut amplitudes = vec![u32::MAX; cap.pair_amplitudes_layout().capacity()];
        let complete = {
            let mut cuts = vec![EventCutSlot::default(); cap.cut_slots()];
            let mut workspace = vec![u32::MAX; cap.workspace_layout().capacity()];
            batch.merge_complete_events(EventMergeStorage {
                sources: &mut sources,
                points: &mut points,
                order: &mut order,
                cuts: &mut cuts,
                edges: &mut edges,
                point_sources: &mut point_sources,
                edge_sources: &mut edge_sources,
                workspace: &mut workspace,
                pair_amplitudes: &mut amplitudes,
            }, token).unwrap()
        };
        check(&complete);
    }).unwrap();
}

pub fn with_support(
    complete: &CompleteEventMerge<'_, '_, '_, '_, '_>,
    short_workspace: bool,
    token: CancellationToken<'_>,
    check: impl FnOnce(&CanonicalSupport<'_, '_, '_, '_>),
) -> Result<()> {
    let cap = complete.canonical_support_capacity()?;
    let mut points: Vec<_> = (0..cap.point_slots()).map(|_| CanonicalPointSlot::default()).collect();
    let mut vertex_order = vec![usize::MAX; cap.vertex_order_slots()];
    let mut edges = vec![CanonicalEdgeSlot::default(); cap.edge_slots()];
    let mut pieces = vec![SupportPieceSlot::default(); cap.piece_slots()];
    let mut amplitudes = vec![u32::MAX; cap.anchor_amplitudes_layout().capacity()];
    let result = {
        let mut atom_order = vec![usize::MAX; cap.atom_order_slots()];
        let mut workspace = vec![u32::MAX; cap.workspace_layout().capacity() - usize::from(short_workspace)];
        complete.canonical_support(CanonicalSupportStorage {
            points: &mut points,
            vertex_order: &mut vertex_order,
            edges: &mut edges,
            pieces: &mut pieces,
            atom_order: &mut atom_order,
            workspace: &mut workspace,
            anchor_amplitudes: &mut amplitudes,
        }, token)?
    };
    check(&result);
    Ok(())
}

pub fn support(
    contours: &[ContourInput<'_, '_, '_>],
    check: impl FnOnce(&CanonicalSupport<'_, '_, '_, '_>),
) {
    with_complete(contours, |complete| {
        with_support(complete, false, CancellationToken::empty(), check).unwrap();
    });
}

pub fn assert_coverage(result: &CanonicalSupport<'_, '_, '_, '_>) {
    let mut cuts = vec![SupportCoverageCutSlot::default(); result.coverage_cut_slots().unwrap()];
    let mut work = vec![u32::MAX; result.coverage_workspace_layout().unwrap().capacity()];
    assert!(result.coverage_matches_input(&mut cuts, &mut work, CancellationToken::empty()).unwrap());
}

pub fn assert_exact(actual: FragmentIntersectionPoint<'_, '_, '_, '_, '_>, expected: [Scalar; 2]) {
    match actual {
        FragmentIntersectionPoint::Input(point) => assert_point(point, expected),
        FragmentIntersectionPoint::Constructed(point) => {
            let x = view(point.x());
            let y = view(point.y());
            assert_point(PointInput { x: &x, y: &y }, expected);
        }
    }
}
