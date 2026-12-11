//! 普通宿主完整父槽与严格来源；旧完成父及Loan仅引用。

use core::cmp::Ordering;
use cosmos_foundation::{CancellationState,CancellationToken,Error,Result,error_new_control_cost,cancellation_token_control_cost,
    checked_usize_to_u64_control_cost,checked_u64_binary_control_cost};
use cosmos_memory::{BufferLayout,Building,LoanBuffer,LoanControlCosts,loan_control_costs,
    buffer_layout_allocation_bytes_control_cost,two_buffer_query_control_cost};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger};
use crate::{NaturalRef,NaturalCapacity,natural_representation_control_cost,natural_left_shift_control_cost};
use crate::cost::{arithmetic::{frame,size},common,standard};
use crate::contract::resource::cost as completion;
use super::host::Out;

pub(super) struct Inputs {
    pub(super) error:Option<u64>,pub(super) observe:Option<u64>,pub(super) len:Option<u64>,
    pub(super) numeric:Option<u64>,pub(super) shl:Option<u64>,pub(super) loan:Option<LoanControlCosts>,
    pub(super) to_u64:Option<u64>,pub(super) binary:Option<u64>,pub(super) allocation:Option<u64>,pub(super) query03b:Option<u64>,
}
pub(super) const fn inputs()->Inputs {
    Inputs {error:error_new_control_cost(),observe:common::observe(cancellation_token_control_cost(),error_new_control_cost()),
        len:standard::len_cost(),numeric:natural_representation_control_cost(),shl:natural_left_shift_control_cost(),
        loan:loan_control_costs::<u32>(),to_u64:checked_usize_to_u64_control_cost(),binary:checked_u64_binary_control_cost(),
        allocation:buffer_layout_allocation_bytes_control_cost::<u32>(),query03b:two_buffer_query_control_cost()}
}
pub(super) const fn run(children:&[Option<u64>;6])->Option<u64> {
    frame(&[(1,size::<&ResourceLedger>()),(2,size::<&NaturalRef<'_>>()),(1,size::<u64>()),
        (1,size::<&NaturalCapacity>()),(1,size::<BufferLayout<u32>>()),(1,size::<CancellationToken<'_>>()),
        (1,size::<Result<BudgetedBuffer<'_,u32,Building>>>()),(1,size::<BudgetedBuffer<'_,u32,Building>>()),
        (1,size::<&mut BudgetedBuffer<'_,u32,Building>>()),(1,size::<LoanBuffer<'_,u32>>()),
        (2,size::<&mut LoanBuffer<'_,u32>>()),(1,size::<&LoanBuffer<'_,u32>>()),(2,size::<usize>()),
        (1,size::<Result<()>>()),(1,size::<bool>()),(1,size::<&mut [u32]>()),
        (1,size::<Result<NaturalRef<'_>>>()),(1,size::<NaturalRef<'_>>()),(1,size::<&NaturalRef<'_>>()),
        (2,size::<Result<Ordering>>()),(1,size::<Error>())],children)
}
pub(super) const fn round(children:&[Option<u64>;13])->Option<u64> {
    frame(&[(2,size::<&[u32]>()),(1,size::<&CancellationState>()),(2,size::<u64>()),
        (1,size::<CancellationToken<'_>>()),(1,size::<Result<()>>()),(4,size::<usize>()),
        (1,size::<Option<u64>>()),(16,size::<u64>()),(2,size::<Result<NaturalRef<'_>>>()),
        (2,size::<NaturalRef<'_>>()),(2,size::<&NaturalRef<'_>>()),(1,size::<Result<NaturalCapacity>>()),
        (1,size::<NaturalCapacity>()),(1,size::<&NaturalCapacity>()),(1,size::<BufferLayout<u32>>()),
        (1,size::<&BufferLayout<u32>>()),(1,size::<Result<u64>>()),(1,size::<bool>()),
        (1,size::<Result<ResourceLedger>>()),(1,size::<ResourceLedger>()),(1,size::<&ResourceLedger>()),
        (1,size::<Result<Ordering>>()),(1,size::<Out>()),(1,size::<Result<Out>>()),(1,size::<Error>())],children)
}
pub(super) const fn compute(leaf:&Inputs)->Option<u64> {
    let loan=match &leaf.loan {Some(loan)=>loan,None=>return None};
    let run=run(&[leaf.shl,leaf.numeric,Some(loan.fill),Some(loan.mut_slice),Some(loan.len),leaf.error]);
    let finish=completion::finish(completion::decide(leaf.observe));
    round(&[completion::make_token(),leaf.observe,leaf.len,size::<usize>(),leaf.to_u64,leaf.binary,
        leaf.shl,leaf.numeric,leaf.allocation,leaf.query03b,run,finish,leaf.error])
}

/// 普通静态源码对象峰值，只供const消费；E另加实际Runtime串行包络。
/// 完整Loan七字段先整体Some再投影，任何必需未知或尺寸/算术超限均None。
/// O(1)时间/空间，无申请、运行求价或权限变化，不代机器栈证明。
pub(super) const fn static_control()->Option<u64> {compute(&inputs())}
