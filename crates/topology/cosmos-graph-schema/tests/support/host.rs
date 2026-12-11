use core::mem::size_of;
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_foundation::checked::{checked_add, checked_mul, checked_sub, checked_usize_to_u64};
use cosmos_graph_schema::{DirectedGraphSource as Source, TopologyCsrCandidateView as Candidate, directed_topology_schema_control_cost};
use cosmos_memory::BufferLayout;
use cosmos_runtime::{BudgetedBuffer, ResourceLedger, resource_entry_control_cost, two_buffer_control_cost};
use super::{copy::copy_fixture, cost::{Outcome, HOST_K, HOST_Q, HOST_C_OUTER}};

/// 同时保留 Source、owner、loan 和未认证 view 的实际资源 helper。
/// 已准许完整费用是前件；所有错误原样退出，owner 真实释放后才退账。
/// O(m+W) 时间，一个 W 字 u64 动态块和 O(1) 控制空间；无断言、格式化、
/// 排序、回调或系统失败注入，copy 仅搬入手列 fixture，不产生图资格。
fn run_schema_owned(n: u64, sources: &[u64], targets: &[u64], words: &[u64], allocation: BufferLayout<u64>, ledger: &ResourceLedger, cancel: CancellationToken<'_>) -> Result<()> {
    let source_result = Source::new(n,sources,targets,cancel);
    let source = source_result?;
    let allocation_result = BudgetedBuffer::try_allocate(ledger,allocation);
    let mut owner = allocation_result?;
    let mut loan = owner.loan();
    let copied = copy_fixture(words,&mut loan,cancel);
    copied?;
    let packed = loan.as_slice();
    let view_result = Candidate::from_packed(&source,packed,cancel);
    let view = view_result?;
    let probed = probe_schema(&source,&view);
    probed?;
    Ok(())
}

/// 只读首 offset，不比较值或图覆盖；O(1)，不是 Checker。
fn probe_schema<'s,'i,'p>(source: &'s Source<'i>, view: &Candidate<'s,'i,'p>) -> Result<()> {
    let binding = view.check_source(source);
    binding?;
    let read = view.offset_value(0);
    let value = read?;
    let _ = value;
    Ok(())
}

/// 三个非空输入载荷在本 fixture 中不重叠，B 为三者实际字节和。
///
/// 外层规划/new 失败返回外 Err；helper 的业务 Result 不提前 ?，总在实际
/// owner 退出后 seal。seal 成功才返回业务结果与快照；seal 失败传播实际
/// IIV。E=H_out+H_run+max(H_copy_loop+H_copy_step,H_probe)+max(E03B,C03E,G,K,Q)。
/// shortfall 仅观察真实预算边界；不是公开准入接口。O(m+W) 时间/一个真实
/// W 字块，平台栈/spill 与 OS/CRT 内部共享成本另核；预算可先于取消。
pub fn schema_round_trip(n: u64, sources: &[u64], targets: &[u64], candidate_words: &[u64], reserve_shortfall: u64, cancel: CancellationToken<'_>) -> Result<Outcome> {
    let size_error = Error::new(ErrorCode::RepresentationCapacityExceeded);
    let source_len = sources.len();
    let target_len = targets.len();
    let word_len = candidate_words.len();
    let mut checked = checked_usize_to_u64(source_len);
    let mut numeric = checked.ok_or(size_error);
    let source_count = numeric?;
    checked = checked_usize_to_u64(target_len); numeric = checked.ok_or(size_error);
    let target_count = numeric?;
    checked = checked_usize_to_u64(word_len); numeric = checked.ok_or(size_error);
    let word_count = numeric?;
    let element_size = size_of::<u64>();
    checked = checked_usize_to_u64(element_size); numeric = checked.ok_or(size_error);
    let element_bytes = numeric?;
    checked = checked_add(source_count,target_count); numeric = checked.ok_or(size_error);
    let source_elements = numeric?;
    checked = checked_add(source_elements,word_count); numeric = checked.ok_or(size_error);
    let borrowed_elements = numeric?;
    checked = checked_mul(borrowed_elements,element_bytes); numeric = checked.ok_or(size_error);
    let borrowed = numeric?;
    let layout_result = BufferLayout::<u64>::for_capacity(word_count);
    let allocation = layout_result?;
    numeric = two_buffer_control_cost::<u64>();
    let e03b = numeric?;
    numeric = resource_entry_control_cost::<u64>();
    let c03e = numeric?;
    numeric = directed_topology_schema_control_cost();
    let c06a = numeric?;
    checked = HOST_K; numeric = checked.ok_or(size_error);
    let primitive_cost = numeric?;
    checked = HOST_Q; numeric = checked.ok_or(size_error);
    let query_cost = numeric?;
    checked = HOST_C_OUTER; numeric = checked.ok_or(size_error);
    let outer_cost = numeric?;
    let mut control = e03b;
    let mut larger = c03e > control;
    if larger { control = c03e; }
    larger = c06a > control;
    if larger { control = c06a; }
    larger = primitive_cost > control;
    if larger { control = primitive_cost; }
    larger = query_cost > control;
    if larger { control = query_cost; }
    checked = checked_add(control,outer_cost); numeric = checked.ok_or(size_error);
    control = numeric?;
    let payload = allocation.allocation_bytes();
    checked = checked_add(borrowed,control); numeric = checked.ok_or(size_error);
    let subtotal = numeric?;
    checked = checked_add(subtotal,payload); numeric = checked.ok_or(size_error);
    let limit = numeric?;
    checked = checked_sub(limit,reserve_shortfall); numeric = checked.ok_or(size_error);
    let reserved = numeric?;
    let ledger_result = ResourceLedger::new(borrowed,control,reserved,limit);
    let ledger = ledger_result?;
    let run_result = run_schema_owned(n,sources,targets,candidate_words,allocation,&ledger,cancel);
    let seal_result = ledger.seal();
    seal_result?;
    let snapshot = ledger.snapshot();
    let assembled = (run_result,snapshot);
    Ok(assembled)
}
