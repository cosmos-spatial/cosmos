use super::{
    capacity::{EventMergeCapacity, check_coverage_layout},
    compare::Comparison,
    emit::{Output, emit},
    input::{ContourInput, EventCandidatePair},
    occurrence::{collect, validate_connections, validate_pairs, validate_sources},
    order::{group_carriers, rank_cuts, rank_points},
    result::EventMerge,
    storage::EventMergeStorage,
};
use crate::{QualifiedContours, overlap_preflight::{invalid, observe}};
use cosmos_foundation::{CancellationToken, Result};

/// @brief 合并一批原始轮廓在提交配对下的精确事件，并按载体输出非零原子开边。
/// @pre 输入在同一单位、平面、坐标系；原始片段按轮廓顺序提供起终端点，
/// 轮廓可空集合，成员非空。各源满足闭片段资格及轮廓连接；片段自身仍是闭支撑。
/// 容量匹配实际批大小和 H/E。各控制及幅值槽独占且初始化。点/边来源槽据实消耗。
/// @post 每个已登记的精确点一个顶点，每个被覆盖的载体间隙一条有向开边，
/// 所有覆盖出现及原轮廓邻接可查。只纳入所提交异载体对的实际交点；
/// 同载体的全部源端点和已登记交点均用于细分。成功后工作区、切分槽可复用。
/// @complexity N 个源、P 个提交对，M≤2N+2P 点记录、C≤2N+4P 切分观察，
/// 时间 O((P+N log(N+1)+M log(M+1)+C log(C+1)) L³+K)，L 为工作分量位数，
/// K 为实际点/边覆盖记录数。空间 O(N+P+K) 个控制槽和 O((P+1)L) 位幅值。
/// @note 参考正向为线字典序和圆逆时针；圆切口只排序，无需插入辅助极值点。
/// @warning 本批无跨对完整性结论。成员轮廓为空、相邻或闭合末首不连通时返回
/// `ContractMismatch`。错误和取消只返回 Err，半成品槽不得作为结果。
/// @thread_safety 无申请或共享写状态；同一组预备存储一次只供一个调用。
pub fn merge_fragment_events<'b, 'w, 'o, 'a, 'n, 'd>(
    contours: &'b [ContourInput<'a, 'n, 'd>],
    pairs: &[EventCandidatePair],
    storage: EventMergeStorage<'b, 'w, 'o, 'a, 'n, 'd>,
    capacity: &EventMergeCapacity,
    cancel: CancellationToken<'_>,
) -> Result<EventMerge<'b, 'o, 'a, 'n, 'd>> {
    merge(contours, None, pairs, storage, capacity, cancel)
}

pub(crate) fn merge_qualified_fragment_events<'b, 'w, 'o, 'a, 'n, 'd>(
    original: QualifiedContours<'b, 'a, 'n, 'd>, pairs: &[EventCandidatePair],
    storage: EventMergeStorage<'b, 'w, 'o, 'a, 'n, 'd>, capacity: &EventMergeCapacity,
    cancel: CancellationToken<'_>,
) -> Result<EventMerge<'b, 'o, 'a, 'n, 'd>> {
    observe(cancel)?;
    if original.count() != capacity.source_slots() || original.limits() != [capacity.h, capacity.e] {
        return Err(invalid());
    }
    merge(original.contours(), Some(original), pairs, storage, capacity, cancel)
}

fn merge<'b, 'w, 'o, 'a, 'n, 'd>(
    contours: &'b [ContourInput<'a, 'n, 'd>], original: Option<QualifiedContours<'b, 'a, 'n, 'd>>,
    pairs: &[EventCandidatePair], storage: EventMergeStorage<'b, 'w, 'o, 'a, 'n, 'd>,
    capacity: &EventMergeCapacity, cancel: CancellationToken<'_>,
) -> Result<EventMerge<'b, 'o, 'a, 'n, 'd>> {
    observe(cancel)?;
    let EventMergeStorage {
        sources,
        points,
        order,
        cuts,
        edges,
        point_sources,
        edge_sources,
        workspace,
        pair_amplitudes,
    } = storage;
    if pairs.len() != capacity.pairs || workspace.len() < capacity.workspace_layout().capacity() {
        return Err(invalid());
    }
    check_coverage_layout(point_sources.len(), edge_sources.len())?;
    let sources = sources
        .get_mut(..capacity.source_slots())
        .ok_or_else(invalid)?;
    let points = points
        .get_mut(..capacity.point_slots())
        .ok_or_else(invalid)?;
    let order = order
        .get_mut(..capacity.order_slots())
        .ok_or_else(invalid)?;
    let cuts = cuts.get_mut(..capacity.cut_slots()).ok_or_else(invalid)?;
    validate_pairs(pairs, sources.len(), cancel)?;
    validate_sources(contours, original.as_ref(), sources, workspace, capacity, cancel)?;
    group_carriers(
        contours,
        sources,
        &mut order[..sources.len()],
        &mut Comparison {
            workspace,
            capacity: capacity.qualification()?,
            cancel,
        },
    )?;

    let (raw_points, raw_cuts) = collect(
        contours, original.as_ref(),
        sources,
        pairs,
        points,
        cuts,
        workspace,
        pair_amplitudes,
        capacity,
        cancel,
    )?;
    let points = &mut points[..raw_points];
    let cuts = &mut cuts[..raw_cuts];
    let mut cmp = Comparison {
        workspace,
        capacity: capacity.ranking()?,
        cancel,
    };
    let node_count = rank_points(points, &mut order[..raw_points], &mut cmp)?;
    let order = &order[..node_count];
    validate_connections(sources, points, cancel)?;
    let cut_count = rank_cuts(contours, sources, points, cuts, &mut cmp)?;
    let mut output = Output {
        edges,
        point_sources,
        edge_sources,
        edge_count: 0,
        point_source_count: 0,
        edge_source_count: 0,
    };
    emit(
        contours,
        sources,
        order,
        points,
        &mut cuts[..cut_count],
        &mut output,
        cancel,
    )?;
    observe(cancel)?;
    Ok(EventMerge {
        contours, original,
        sources,
        points,
        order,
        edges: &output.edges[..output.edge_count],
        point_sources: &output.point_sources[..output.point_source_count],
        edge_sources: &output.edge_sources[..output.edge_source_count],
    })
}
