use cosmos_foundation::{CancellationState, CancellationToken, Error, ErrorCode, Result};
use cosmos_foundation::checked::{checked_add, checked_mul, checked_sub, checked_usize_to_u64};
use cosmos_graph_schema::DirectedGraphSource;
use cosmos_index::check_permutation;
use cosmos_memory::{BufferLayout, Building, bitmap_storage_bytes};
use cosmos_runtime::{ResourceLedger, LedgerSnapshot, BudgetedBuffer};
use crate::common::observe;
use super::host_cost;

pub(super) type Plan = (BufferLayout<u64>,BufferLayout<u64>,BufferLayout<u8>);
pub(super) type Outcome = (Result<()>,LedgerSnapshot);

/// 六个独立真实输入范围及独立state全寿命计B；三Layout完整容量计D。
/// 入口先取消，规划全部受检，new失败无账目/伪快照。run退出已释放所有
/// owner，随后seal/保原错/仅成功末取消。O(n+m)时间，动态D固定不增长；
/// 无输入写入、回调、fault注入或发布资格，机器栈另核。
pub(super) fn endpoint_round_trip(old_n: u64,new_n: u64,
    old_sources: &[u64],old_targets: &[u64],new_sources: &[u64],new_targets: &[u64],
    p_v: &[u64],p_e: &[u64],reserve_shortfall: u64,state: &CancellationState) -> Result<Outcome> {
    let token = state.token();
    let observed = observe(token);
    observed?;
    let size_error = Error::new(ErrorCode::RepresentationCapacityExceeded);
    let mut numeric = borrowed_bytes(old_sources,old_targets,new_sources,new_targets,p_v,p_e);
    let borrowed = numeric?;
    let source_len = old_sources.len();
    let mut checked = checked_usize_to_u64(source_len);
    numeric = checked.ok_or(size_error);
    let m = numeric?;
    let planned = workspace_plan(old_n,m);
    let plan = planned?;
    let (q_v_layout,q_e_layout,marks_layout) = plan;
    numeric = host_cost::host_control_cost();
    let control = numeric?;
    let dv = q_v_layout.allocation_bytes();
    let de = q_e_layout.allocation_bytes();
    let db = marks_layout.allocation_bytes();
    checked = checked_add(dv,de); numeric = checked.ok_or(size_error);
    let partial = numeric?;
    checked = checked_add(partial,db); numeric = checked.ok_or(size_error);
    let payload = numeric?;
    checked = checked_add(borrowed,control); numeric = checked.ok_or(size_error);
    let subtotal = numeric?;
    checked = checked_add(subtotal,payload); numeric = checked.ok_or(size_error);
    let limit = numeric?;
    checked = checked_sub(limit,reserve_shortfall); numeric = checked.ok_or(size_error);
    let reserved = numeric?;
    let created = ResourceLedger::new(borrowed,control,reserved,limit);
    let ledger = created?;
    let ledger_ref = &ledger;
    let business = run(old_n,new_n,old_sources,old_targets,new_sources,new_targets,p_v,p_e,
        q_v_layout,q_e_layout,marks_layout,ledger_ref,token);
    let finished = finish(business,ledger_ref,token);
    finished
}

/// 计全部实际尾部，state尺寸在const中完整换算，不按逻辑长度裁短。
pub(super) fn borrowed_bytes(a: &[u64],b: &[u64],c: &[u64],d: &[u64],v: &[u64],e: &[u64]) -> Result<u64> {
    let size_error = Error::new(ErrorCode::RepresentationCapacityExceeded);
    let mut total = 0;
    let mut numeric = column_bytes(a);
    let mut item = numeric?;
    let mut checked = checked_add(total,item); numeric = checked.ok_or(size_error); total = numeric?;
    numeric = column_bytes(b); item = numeric?;
    checked = checked_add(total,item); numeric = checked.ok_or(size_error); total = numeric?;
    numeric = column_bytes(c); item = numeric?;
    checked = checked_add(total,item); numeric = checked.ok_or(size_error); total = numeric?;
    numeric = column_bytes(d); item = numeric?;
    checked = checked_add(total,item); numeric = checked.ok_or(size_error); total = numeric?;
    numeric = column_bytes(v); item = numeric?;
    checked = checked_add(total,item); numeric = checked.ok_or(size_error); total = numeric?;
    numeric = column_bytes(e); item = numeric?;
    checked = checked_add(total,item); numeric = checked.ok_or(size_error); total = numeric?;
    checked = const { super::super::cost::arithmetic::size::<CancellationState>() };
    numeric = checked.ok_or(size_error); item = numeric?;
    checked = checked_add(total,item); numeric = checked.ok_or(size_error);
    numeric
}

/// 单列真实完整字节，转换及乘法溢出确定拒绝；O(1)，无申请。
fn column_bytes(column: &[u64]) -> Result<u64> {
    let size_error = Error::new(ErrorCode::RepresentationCapacityExceeded);
    let len = column.len();
    let element_size = core::mem::size_of::<u64>();
    let mut checked = checked_usize_to_u64(len);
    let mut numeric = checked.ok_or(size_error);
    let count = numeric?;
    checked = checked_usize_to_u64(element_size); numeric = checked.ok_or(size_error);
    let element_bytes = numeric?;
    checked = checked_mul(count,element_bytes); numeric = checked.ok_or(size_error);
    numeric
}

/// 共用位图取max(n,m)完整容量；每轮prepare/reset由check_permutation执行。
pub(super) fn workspace_plan(n: u64,m: u64) -> Result<Plan> {
    let size_error = Error::new(ErrorCode::RepresentationCapacityExceeded);
    let larger = n > m;
    let bits = if larger { n } else { m };
    let mut wide = BufferLayout::<u64>::for_capacity(n);
    let q_v = wide?;
    wide = BufferLayout::<u64>::for_capacity(m);
    let q_e = wide?;
    let bytes_result = bitmap_storage_bytes(bits);
    let bytes = bytes_result?;
    let checked = checked_usize_to_u64(bytes);
    let numeric = checked.ok_or(size_error);
    let capacity8 = numeric?;
    let narrow = BufferLayout::<u8>::for_capacity(capacity8);
    let marks = narrow?;
    let plan = (q_v,q_e,marks);
    Ok(plan)
}

/// 真实Source在申请前完整构造；每次申请失败沿RAII释放已经取得的owner。
/// 两map返回后借用全结束，显式marks/qE/qV drop，真实归还后Runtime退账。
pub(super) fn run(old_n: u64,new_n: u64,old_sources: &[u64],old_targets: &[u64],new_sources: &[u64],new_targets: &[u64],
    p_v: &[u64],p_e: &[u64],q_v_layout: BufferLayout<u64>,q_e_layout: BufferLayout<u64>,marks_layout: BufferLayout<u8>,
    ledger: &ResourceLedger,token: CancellationToken<'_>) -> Result<()> {
    let old_result = DirectedGraphSource::new(old_n,old_sources,old_targets,token);
    let old = old_result?;
    let new_result = DirectedGraphSource::new(new_n,new_sources,new_targets,token);
    let new = new_result?;
    let old_ref = &old;
    let new_ref = &new;
    let mut allocated64 = BudgetedBuffer::try_allocate(ledger,q_v_layout);
    let mut q_v = allocated64?;
    allocated64 = BudgetedBuffer::try_allocate(ledger,q_e_layout);
    let mut q_e = allocated64?;
    let allocated8 = BudgetedBuffer::try_allocate(ledger,marks_layout);
    let mut marks = allocated8?;
    let business = with_maps(old_ref,new_ref,p_v,p_e,&mut q_v,&mut q_e,&mut marks,token);
    core::mem::drop(marks);
    core::mem::drop(q_e);
    core::mem::drop(q_v);
    business
}

/// 两q和map同时存活；第一次marks借用由检查消费并结束，第二次重新loan。
/// 各真实最终Source域直接构图间排列，不使用临时假域或回填输入。
fn with_maps(old: &DirectedGraphSource<'_>,new: &DirectedGraphSource<'_>,p_v: &[u64],p_e: &[u64],
    q_v_owner: &mut BudgetedBuffer<'_,u64,Building>,q_e_owner: &mut BudgetedBuffer<'_,u64,Building>,
    marks_owner: &mut BudgetedBuffer<'_,u8,Building>,token: CancellationToken<'_>) -> Result<()> {
    let old_v = old.vertex_domain();
    let new_v = new.vertex_domain();
    let old_e = old.edge_domain();
    let new_e = new.edge_domain();
    let mut q_v = q_v_owner.loan();
    let mut q_e = q_e_owner.loan();
    let vertex_marks = marks_owner.loan();
    let vertices_result = check_permutation(old_v,new_v,p_v,&mut q_v,vertex_marks,token);
    let vertices = vertices_result?;
    let edge_marks = marks_owner.loan();
    let edges_result = check_permutation(old_e,new_e,p_e,&mut q_e,edge_marks,token);
    let edges = edges_result?;
    let vertices_ref = &vertices;
    let edges_ref = &edges;
    let checked = super::super::check_directed_endpoint_renumbering(old,new,vertices_ref,edges_ref,token);
    checked?;
    Ok(())
}

/// seal失败外Err；已有业务错不受迟到取消覆盖，仅成功业务最后观察同token。
pub(super) fn finish(business: Result<()>,ledger: &ResourceLedger,token: CancellationToken<'_>) -> Result<Outcome> {
    let sealed = ledger.seal();
    sealed?;
    let final_result = match business {
        Err(business_error) => Err(business_error),
        Ok(()) => {
            let observed = observe(token);
            match observed { Ok(()) => Ok(()), Err(cancelled) => Err(cancelled) }
        }
    };
    let snapshot = ledger.snapshot();
    let outcome = (final_result,snapshot);
    Ok(outcome)
}
