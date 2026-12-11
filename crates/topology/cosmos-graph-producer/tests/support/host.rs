use core::mem::size_of;
use cosmos_foundation::{CancellationToken,Error,ErrorCode,Result};
use cosmos_foundation::checked::{checked_add,checked_mul,checked_sub,checked_usize_to_u64};
use cosmos_graph_schema::{DirectedGraphSource,DirectedTopologyCsrLayout};
use cosmos_graph_producer::{build_directed_topology_csr,directed_topology_producer_control_cost};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger,resource_entry_control_cost,two_buffer_control_cost};
use super::cost::{Outcome,HOST_K,HOST_Q,HOST_PARENT};

/// 实际来源→单 owner→Loan→Producer→结束写借用→freeze→直接回收。
/// 所有失败原样传播；freeze 失败持有完整原 owner，显式 drop 后再返回。
/// O(n+m) 时间/一个完整布局动态块及 O(1) 控制；不读 Frozen、不签发认证。
fn run_producer_owned(n: u64, sources: &[u64], targets: &[u64], layout: DirectedTopologyCsrLayout, ledger: &ResourceLedger, token: CancellationToken<'_>) -> Result<()> {
    let source_result=DirectedGraphSource::new(n,sources,targets,token);
    let source=source_result?;
    let allocation=layout.allocation_layout();
    let expected=layout.element_count();
    let allocation_result=BudgetedBuffer::try_allocate(ledger,allocation);
    let mut owner=allocation_result?;
    {
        let mut loan=owner.loan();
        let built=build_directed_topology_csr(&source,&mut loan,token);
        built?;
    }
    let freeze_result=owner.freeze(expected);
    let _frozen=match freeze_result {
        Ok(matched_frozen)=>matched_frozen,
        Err(matched_failure)=>{
            let (error,recovered)=matched_failure;
            core::mem::drop(recovered);
            return Err(error);
        }
    };
    Ok(())
}

/// 两条实际输入分别计 B；完整费用先规划，helper 业务 Result 无条件经过 seal。
///
/// 外 Err 表示规划/new/seal 失败，外 Ok 保留真实业务成功或失败及封账快照。
/// E=Hout+Hrun+Hdrop+max(E03B,C03E,C06B,K,Q)，不写死本机费用。实际 owner
/// 回收后才 seal；不 prepare_shared/finish，不承诺完整平台内部栈成本。
/// O(n+m)，一个完整布局块，输入与新块不重叠；无回调或共享可写结果。
pub fn producer_round_trip(n: u64, sources: &[u64], targets: &[u64], shortfall: u64, token: CancellationToken<'_>) -> Result<Outcome> {
    let size_error=Error::new(ErrorCode::RepresentationCapacityExceeded);
    let source_len=sources.len();
    let target_len=targets.len();
    let element_size=size_of::<u64>();
    let mut checked=checked_usize_to_u64(source_len);
    let mut numeric=checked.ok_or(size_error); let source_count=numeric?;
    checked=checked_usize_to_u64(target_len); numeric=checked.ok_or(size_error); let target_count=numeric?;
    checked=checked_usize_to_u64(element_size); numeric=checked.ok_or(size_error); let element_bytes=numeric?;
    checked=checked_add(source_count,target_count); numeric=checked.ok_or(size_error); let source_elements=numeric?;
    checked=checked_mul(source_elements,element_bytes); numeric=checked.ok_or(size_error); let borrowed=numeric?;
    let requested=DirectedTopologyCsrLayout::new(n,source_count); let layout=requested?;
    let allocation=layout.allocation_layout();
    numeric=two_buffer_control_cost::<u64>(); let e03b=numeric?;
    numeric=resource_entry_control_cost::<u64>(); let c03e=numeric?;
    numeric=directed_topology_producer_control_cost(); let c06b=numeric?;
    checked=HOST_K; numeric=checked.ok_or(size_error); let primitive_cost=numeric?;
    checked=HOST_Q; numeric=checked.ok_or(size_error); let query_cost=numeric?;
    checked=HOST_PARENT; numeric=checked.ok_or(size_error); let outer_cost=numeric?;
    let mut control=e03b;
    let mut larger=c03e>control; if larger { control=c03e; }
    larger=c06b>control; if larger { control=c06b; }
    larger=primitive_cost>control; if larger { control=primitive_cost; }
    larger=query_cost>control; if larger { control=query_cost; }
    checked=checked_add(outer_cost,control); numeric=checked.ok_or(size_error); control=numeric?;
    let payload=allocation.allocation_bytes();
    checked=checked_add(borrowed,control); numeric=checked.ok_or(size_error); let subtotal=numeric?;
    checked=checked_add(subtotal,payload); numeric=checked.ok_or(size_error); let limit=numeric?;
    checked=checked_sub(limit,shortfall); numeric=checked.ok_or(size_error); let reserved=numeric?;
    let created=ResourceLedger::new(borrowed,control,reserved,limit); let ledger=created?;
    let run_result=run_producer_owned(n,sources,targets,layout,&ledger,token);
    let seal_result=ledger.seal(); seal_result?;
    let snapshot=ledger.snapshot();
    let assembled=(run_result,snapshot);
    Ok(assembled)
}
