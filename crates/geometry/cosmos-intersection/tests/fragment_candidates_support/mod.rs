//! 候选和归并的独占测试缓冲。
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::*;

pub fn with_candidates(
    contours: &[ContourInput<'_, '_, '_>],
    pair_limit: usize,
    cancel: CancellationToken<'_>,
    check: impl FnOnce(&FragmentCandidates<'_, '_, '_, '_, '_>),
) -> Result<()> {
    run(contours, Some(pair_limit), [16, 16], cancel, |result| check(&result))
}

pub fn with_measured_candidates(
    contours: &[ContourInput<'_, '_, '_>],
    cancel: CancellationToken<'_>,
    check: impl FnOnce(&FragmentCandidates<'_, '_, '_, '_, '_>),
) -> Result<()> {
    with_measured_candidates_with_limit(contours, 16, cancel, check)
}

pub fn with_measured_candidates_with_limit(
    contours: &[ContourInput<'_, '_, '_>],
    component_bits: u64,
    cancel: CancellationToken<'_>,
    check: impl FnOnce(&FragmentCandidates<'_, '_, '_, '_, '_>),
) -> Result<()> {
    run(contours, None, [component_bits, 16], cancel, |result| check(&result))
}

pub fn run(
    contours: &[ContourInput<'_, '_, '_>],
    pair_limit: Option<usize>,
    [h, e]: [u64; 2],
    cancel: CancellationToken<'_>,
    check: impl FnOnce(FragmentCandidates<'_, '_, '_, '_, '_>),
) -> Result<()> {
    let n = contours.iter().map(|c| c.fragments.len()).sum();
    let capacity = fragment_candidate_capacity(n, h, e)?;
    let mut work = ScanStorage::new(&capacity);
    let limit = match pair_limit {
        Some(limit) => limit,
        None => count_fragment_candidates(contours, work.borrow(), &capacity, cancel)?,
    };
    let mut pairs = vec![[usize::MAX; 2]; limit];
    let result =
        generate_fragment_candidates(contours, work.borrow(), &mut pairs, &capacity, cancel)?;
    if pair_limit.is_none() {
        assert_eq!(result.pairs().len(), limit);
    }
    // 候选视图仍活跃时立即销毁全部扫描暂存。
    drop(work);
    check(result);
    Ok(())
}

struct ScanStorage {
    bounds: Vec<FragmentBoundsSlot>,
    events: Vec<usize>,
    tree: Vec<usize>,
    workspace: Vec<u32>,
}

impl ScanStorage {
    fn new(capacity: &FragmentCandidateCapacity) -> Self {
        Self {
            bounds: vec![FragmentBoundsSlot::default(); capacity.bounds_slots()],
            events: vec![usize::MAX; capacity.event_slots()],
            tree: vec![usize::MAX; capacity.tree_slots()],
            workspace: vec![u32::MAX; capacity.workspace_layout().capacity()],
        }
    }

    fn borrow(&mut self) -> FragmentCandidateWorkspace<'_> {
        FragmentCandidateWorkspace {
            bounds: &mut self.bounds,
            events: &mut self.events,
            tree: &mut self.tree,
            workspace: &mut self.workspace,
        }
    }
}

pub fn with_merge(
    candidates: &FragmentCandidates<'_, '_, '_, '_, '_>,
    check: impl FnOnce(&EventMerge<'_, '_, '_, '_, '_>),
) {
    let cap = candidates.merge_capacity().unwrap();
    check(
        &candidates
            .merge_events(
                EventMergeStorage {
                    sources: &mut vec![EventSource::default(); cap.source_slots()],
                    points: &mut (0..cap.point_slots())
                        .map(|_| EventPointSlot::default())
                        .collect::<Vec<_>>(),
                    order: &mut vec![usize::MAX; cap.order_slots()],
                    cuts: &mut vec![EventCutSlot::default(); cap.cut_slots()],
                    edges: &mut vec![EventEdge::default(); cap.edge_slots()],
                    point_sources: &mut vec![PointCoverageSlot::default(); 64],
                    edge_sources: &mut vec![EdgeCoverageSlot::default(); 64],
                    workspace: &mut vec![u32::MAX; cap.workspace_layout().capacity()],
                    pair_amplitudes: &mut vec![u32::MAX; cap.pair_amplitudes_layout().capacity()],
                },
                CancellationToken::empty(),
            )
            .unwrap(),
    );
}
