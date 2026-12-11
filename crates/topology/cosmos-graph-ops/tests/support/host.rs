use core::mem::size_of;
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_foundation::checked::{checked_add, checked_mul, checked_sub, checked_usize_to_u64};
use cosmos_graph_schema::{DirectedGraphSource, DirectedTopologyCsrLayout};
use cosmos_memory::SharedControlLayout;
use cosmos_runtime::ResourceLedger;
use cosmos_graph_ops::{prepare_directed_topology_result, directed_topology_operation_control_cost};
use super::{common::observe, cost::{Outcome, HOST_PARENT}};

/// 两列不重叠输入经真实完整 worker、最终发布及唯一收口，W=0。
///
/// B 为两个真实列字节，E=A_host+C_ops，L=B+E+D+Q，R=L-shortfall；
/// 全部受检。worker 返回后先结束 Source，再消费仅借 ledger 的 Prepared。
/// 错误分支释放原 owner 后才 seal；成功 ClosedWithResult 后只观察快照、
/// 移动 Outcome 并无失败返回。结果不借输入/Source/ledger，驱动读取在外。
/// 时间 O(n+m)，额外 O(1) 控制和唯一 CSR/控制块；不含驱动 Vec 或断言。
pub fn graph_round_trip(n: u64, sources: &[u64], targets: &[u64], shortfall: u64, token: CancellationToken<'_>) -> Result<Outcome> {
    let observed = observe(token);
    observed?;
    let size_error = Error::new(ErrorCode::RepresentationCapacityExceeded);
    let source_len = sources.len();
    let target_len = targets.len();
    let element_size = size_of::<u64>();
    let mut checked = checked_usize_to_u64(source_len);
    let mut numeric = checked.ok_or(size_error);
    let source_count = numeric?;
    checked = checked_usize_to_u64(target_len); numeric = checked.ok_or(size_error);
    let target_count = numeric?;
    checked = checked_usize_to_u64(element_size); numeric = checked.ok_or(size_error);
    let element_bytes = numeric?;
    checked = checked_add(source_count, target_count); numeric = checked.ok_or(size_error);
    let source_elements = numeric?;
    checked = checked_mul(source_elements, element_bytes); numeric = checked.ok_or(size_error);
    let borrowed = numeric?;
    let source_result = DirectedGraphSource::new(n, sources, targets, token);
    let source = source_result?;
    let requested = DirectedTopologyCsrLayout::new(n, source_count);
    let layout = requested?;
    let layout_ref = &layout;
    let allocation = layout_ref.allocation_layout();
    let allocation_ref = &allocation;
    let payload = allocation_ref.allocation_bytes();
    let requested_control = SharedControlLayout::<u64>::for_type();
    let control_layout = requested_control?;
    let control_layout_ref = &control_layout;
    let control = control_layout_ref.allocation_bytes();
    numeric = directed_topology_operation_control_cost();
    let c_ops = numeric?;
    checked = HOST_PARENT; numeric = checked.ok_or(size_error);
    let parent = numeric?;
    checked = checked_add(parent, c_ops); numeric = checked.ok_or(size_error);
    let exit = numeric?;
    checked = checked_add(borrowed, exit); numeric = checked.ok_or(size_error);
    let subtotal = numeric?;
    checked = checked_add(subtotal, payload); numeric = checked.ok_or(size_error);
    let with_payload = numeric?;
    checked = checked_add(with_payload, control); numeric = checked.ok_or(size_error);
    let limit = numeric?;
    checked = checked_sub(limit, shortfall); numeric = checked.ok_or(size_error);
    let reserved = numeric?;
    let created = ResourceLedger::new(borrowed, exit, reserved, limit);
    let ledger = created?;
    let ledger_ref = &ledger;
    let source_ref = &source;
    let prepared_result = prepare_directed_topology_result(source_ref, layout, ledger_ref, token);
    drop(source);
    let run_result = match prepared_result {
        Ok(prepared) => {
            let finished = prepared.finish_for_return(token);
            match finished {
                Ok(matched_result) => Ok(matched_result),
                Err(finish_failure) => {
                    let (finish_error, returned_prepared) = finish_failure;
                    drop(returned_prepared);
                    Err(finish_error)
                }
            }
        }
        Err(worker_error) => Err(worker_error),
    };
    let run_ref = &run_result;
    match run_ref {
        Ok(_) => {},
        Err(_) => {
            let seal_result = ledger_ref.seal();
            seal_result?;
        }
    }
    let snapshot = ledger_ref.snapshot();
    let assembled = (run_result, snapshot);
    Ok(assembled)
}
