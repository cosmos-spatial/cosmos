use core::mem::size_of;
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_foundation::checked::{checked_add, checked_mul, checked_sub, checked_usize_to_u64};
use cosmos_graph_schema::SourceTreeLayout;
use cosmos_graph_producer::{build_source_tree, source_tree_producer_control_cost};
use cosmos_index::U64KeySource;
use cosmos_runtime::{BudgetedBuffer, ResourceLedger, resource_entry_control_cost, two_buffer_control_cost};
use super::cost::{self, Outcome};

/// 真实Source→单owner→Loan→构造→结束Loan→freeze→回收；先取消再申请。
///
/// layout源自同一keys.len；成功build保证初始化长度等于expected，故正常
/// freeze失败不可达。仍保留完整失败tuple、恢复owner及显式drop，不注入错误
/// expected。返回前Frozen或失败owner均已实际释放；不读Frozen、不签发认证。
/// n为输入数，O(n)时间、一个完整布局块和O(1)控制；无回调或共享可写结果。
fn run_tree_owned<K>(keys: &[u64], layout: SourceTreeLayout, ledger: &ResourceLedger, token: CancellationToken<'_>) -> Result<()> {
    let cancelled = token.is_cancelled();
    if cancelled { return Err(Error::new(ErrorCode::Cancelled)); }
    let source_result = U64KeySource::<K>::new(keys);
    let source = source_result?;
    let allocation = layout.allocation_layout();
    let expected = layout.element_count();
    let allocation_result = BudgetedBuffer::try_allocate(ledger, allocation);
    let mut owner = allocation_result?;
    {
        let mut loan = owner.loan();
        let built = build_source_tree(&source, &mut loan, token);
        built?;
    }
    let freeze_result = owner.freeze(expected);
    let _frozen = match freeze_result {
        Ok(matched_frozen) => matched_frozen,
        Err(matched_failure) => {
            let (error,recovered) = matched_failure;
            core::mem::drop(recovered);
            return Err(error);
        }
    };
    Ok(())
}

/// 单实际输入计完整B，E=Ahost+max(E03B,C03E,C07B,Khost,Qhost)，L=B+E+D。
///
/// 外Err仅为规划/new/seal失败；业务Result不提前?，helper全部资源回收后
/// 无条件seal并返回快照。shortfall从已算完整limit受检减去；未知不记零。
/// O(n)时间/O(1)控制、一个完整输出块；驱动断言和日志不属于受控宿主。
pub fn tree_producer_round_trip<K>(keys: &[u64], shortfall: u64, token: CancellationToken<'_>) -> Result<Outcome> {
    let size_error = Error::new(ErrorCode::RepresentationCapacityExceeded);
    let key_len = keys.len();
    let element_size = size_of::<u64>();
    let mut checked = checked_usize_to_u64(key_len);
    let mut numeric = checked.ok_or(size_error);
    let key_count = numeric?;
    checked = checked_usize_to_u64(element_size);
    numeric = checked.ok_or(size_error);
    let element_bytes = numeric?;
    checked = checked_mul(key_count, element_bytes);
    numeric = checked.ok_or(size_error);
    let borrowed = numeric?;
    let requested = SourceTreeLayout::new(key_count);
    let layout = requested?;
    let allocation = layout.allocation_layout();
    numeric = two_buffer_control_cost::<u64>();
    let e03b = numeric?;
    numeric = resource_entry_control_cost::<u64>();
    let c03e = numeric?;
    numeric = source_tree_producer_control_cost::<K>();
    let c07b = numeric?;
    checked = const { cost::primitive::<K>() };
    numeric = checked.ok_or(size_error);
    let primitive_cost = numeric?;
    checked = const { cost::query::<K>() };
    numeric = checked.ok_or(size_error);
    let query_cost = numeric?;
    checked = const { cost::outer::<K>() };
    numeric = checked.ok_or(size_error);
    let outer_cost = numeric?;
    let mut control = e03b;
    let mut larger = c03e > control;
    if larger { control = c03e; }
    larger = c07b > control;
    if larger { control = c07b; }
    larger = primitive_cost > control;
    if larger { control = primitive_cost; }
    larger = query_cost > control;
    if larger { control = query_cost; }
    checked = checked_add(outer_cost, control);
    numeric = checked.ok_or(size_error);
    control = numeric?;
    let payload = allocation.allocation_bytes();
    checked = checked_add(borrowed, control);
    numeric = checked.ok_or(size_error);
    let subtotal = numeric?;
    checked = checked_add(subtotal, payload);
    numeric = checked.ok_or(size_error);
    let limit = numeric?;
    checked = checked_sub(limit, shortfall);
    numeric = checked.ok_or(size_error);
    let reserved = numeric?;
    let created = ResourceLedger::new(borrowed, control, reserved, limit);
    let ledger = created?;
    let run_result = run_tree_owned::<K>(keys, layout, &ledger, token);
    let sealed = ledger.seal();
    sealed?;
    let snapshot = ledger.snapshot();
    let assembled = (run_result,snapshot);
    Ok(assembled)
}
