use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_graph_schema::{DirectedGraphSource, TopologyCsrCandidateView};
use crate::common::observe;

/// 完整消费 n 次入行及 m 个邻接槽，保留跨步严格顺序事实。
/// 已通过 offsets_loop 是前件；O(n+m)/O(1)，无申请、回调或共享写入。
pub(crate) fn rows_loop(source: &DirectedGraphSource<'_>, view: &TopologyCsrCandidateView<'_, '_, '_>, n: u64, m: u64, token: CancellationToken<'_>) -> Result<()> {
    let mut row = 0;
    let mut slot = 0;
    let mut row_end = 0;
    let mut previous = 0;
    let mut have_previous = false;
    loop {
        let row_ref = &mut row;
        let slot_ref = &mut slot;
        let end_ref = &mut row_end;
        let previous_ref = &mut previous;
        let have_ref = &mut have_previous;
        let stepped = rows_step(source, view, n, m, row_ref, slot_ref, end_ref, previous_ref, have_ref, token);
        let complete = stepped?;
        if complete { return Ok(()); }
    }
}

/// 至多处理 256 个入行或边事件；空行入行同样消耗事件。
///
/// 前件为同一 Source/View、完整偏移已通过及由 loop 初态连续推进的状态。
/// row0 尚未入行；row>0 的当前顶点为 row-1。真实行归属和严格边号递增
/// 配合完整 m 槽推出全部输入边恰一次；平行边保留不同边号。每边还比较
/// 候选两端点与真实 Source。previous/have_previous 跨步保留，仅入新行
/// 清除 have_previous。坏候选拒绝，私有状态失配 IIV，入口受理取消；
/// 成功边才推进 slot。O(256) 时间/O(1) 控制空间，无申请或共享写入。
#[allow(clippy::too_many_arguments)]
pub(crate) fn rows_step(source: &DirectedGraphSource<'_>, view: &TopologyCsrCandidateView<'_, '_, '_>, n: u64, m: u64, row_ref: &mut u64, slot_ref: &mut u64, end_ref: &mut u64, previous_ref: &mut u64, have_ref: &mut bool, token: CancellationToken<'_>) -> Result<bool> {
    let mut operation = observe(token);
    operation?;
    operation = view.check_source(source);
    operation?;
    let mut row = *row_ref;
    let mut slot = *slot_ref;
    let mut row_end = *end_ref;
    let mut previous = *previous_ref;
    let mut have_previous = *have_ref;
    let mut invalid = row > n;
    if invalid { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    invalid = slot > row_end;
    if invalid { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    invalid = row_end > m;
    if invalid { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    if row == 0 {
        invalid = row_end != 0;
        if invalid { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    }
    let edges = source.edge_domain();
    let mut work: usize = 0;
    let mut active = work < 256;
    let mut numeric: Result<u64>;
    let mut complete: bool;
    while active {
        let row_done = slot == row_end;
        if row_done {
            complete = row == n;
            if complete {
                invalid = slot != m;
                if invalid { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
                return Ok(true);
            }
            let boundary = row + 1;
            numeric = view.offset_value(boundary);
            let next_end = numeric?;
            invalid = next_end < slot;
            if invalid { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
            invalid = next_end > m;
            if invalid { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
            row += 1;
            row_end = next_end;
            have_previous = false;
            *row_ref = row;
            *end_ref = row_end;
            *have_ref = have_previous;
        } else {
            let current_vertex = row - 1;
            numeric = view.out_edge_value(slot);
            let edge_number = numeric?;
            invalid = edge_number >= m;
            if invalid { return Err(Error::new(ErrorCode::CandidateRejected)); }
            let edge_result = edges.position(edge_number);
            let edge = edge_result?;
            let mut position_result = source.edge_source(edge);
            let source_position = position_result?;
            let source_value = source_position.index();
            position_result = source.edge_target(edge);
            let target_position = position_result?;
            let target_value = target_position.index();
            numeric = view.source_value(edge);
            let candidate_source = numeric?;
            numeric = view.target_value(edge);
            let candidate_target = numeric?;
            invalid = candidate_source != source_value;
            if invalid { return Err(Error::new(ErrorCode::CandidateRejected)); }
            invalid = candidate_target != target_value;
            if invalid { return Err(Error::new(ErrorCode::CandidateRejected)); }
            invalid = source_value != current_vertex;
            if invalid { return Err(Error::new(ErrorCode::CandidateRejected)); }
            if have_previous {
                invalid = edge_number <= previous;
                if invalid { return Err(Error::new(ErrorCode::CandidateRejected)); }
            }
            slot += 1;
            previous = edge_number;
            have_previous = true;
            *slot_ref = slot;
            *previous_ref = previous;
            *have_ref = have_previous;
        }
        work += 1;
        active = work < 256;
    }
    complete = row == n;
    if complete { complete = slot == m; }
    if complete { complete = slot == row_end; }
    Ok(complete)
}
