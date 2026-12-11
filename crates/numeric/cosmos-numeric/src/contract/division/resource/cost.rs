//! 普通单owner宿主完整H/Q及标准二分接口TCB；不是机器栈。
use core::cmp::Ordering;
use cosmos_foundation::{CancellationState,CancellationToken,Error,Result};
use cosmos_memory::{BufferLayout,Building,LoanBuffer};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger};
use crate::{NaturalRef,NaturalCapacity};
use crate::cost::arithmetic::{frame,size};
use crate::contract::resource::cost as completion;
use super::host::Out;

use cosmos_foundation::{error_new_control_cost,cancellation_token_control_cost,checked_usize_to_u64_control_cost,checked_u64_binary_control_cost};
use cosmos_memory::{LoanControlCosts,loan_control_costs,buffer_layout_allocation_bytes_control_cost,buffer_layout_for_capacity_control_cost,buffer_layout_capacity_control_cost,two_buffer_query_control_cost};
use crate::{natural_representation_control_cost,natural_division_control_cost};
use crate::cost::{common,standard};
pub(super) struct Inputs {
pub(super) error:Option<u64>,pub(super) observe:Option<u64>,pub(super) len:Option<u64>,pub(super) numeric:Option<u64>,pub(super) division:Option<u64>,pub(super) loan:Option<LoanControlCosts>,
pub(super) to_u64:Option<u64>,pub(super) binary:Option<u64>,pub(super) allocation:Option<u64>,pub(super) query03b:Option<u64>,pub(super) layout_for:Option<u64>,pub(super) layout_cap:Option<u64>,
}
pub(super) const fn inputs()->Inputs {Inputs {error:error_new_control_cost(),observe:common::observe(cancellation_token_control_cost(),error_new_control_cost()),len:standard::len_cost(),numeric:natural_representation_control_cost(),division:natural_division_control_cost(),loan:loan_control_costs::<u32>(),to_u64:checked_usize_to_u64_control_cost(),binary:checked_u64_binary_control_cost(),allocation:buffer_layout_allocation_bytes_control_cost::<u32>(),query03b:two_buffer_query_control_cost(),layout_for:buffer_layout_for_capacity_control_cost::<u32>(),layout_cap:buffer_layout_capacity_control_cost::<u32>()}}
pub(super) const fn std_split(children:&[Option<u64>;0])->Option<u64> {frame(&[(1,size::<&mut[u32]>()),(1,size::<usize>()),(1,size::<Option<(&mut[u32],&mut[u32])>>())],children)}
pub(super) const fn split(children:&[Option<u64>;4])->Option<u64> {frame(&[(4,size::<&mut[u32]>()),(2,size::<&NaturalCapacity>()),(4,size::<usize>()),(2,size::<bool>()),(1,size::<Option<(&mut[u32],&mut[u32])>>()),(2,size::<(&mut[u32],&mut[u32])>()),(1,size::<Result<(&mut[u32],&mut[u32])>>()),(1,size::<Error>())],children)}
pub(super) const fn run(children:&[Option<u64>;8])->Option<u64> {frame(&[(1,size::<&ResourceLedger>()),(4,size::<&NaturalRef<'_>>()),(2,size::<&NaturalCapacity>()),(1,size::<BufferLayout<u32>>()),(1,size::<CancellationToken<'_>>()),(1,size::<Result<BudgetedBuffer<'_,u32,Building>>>()),(1,size::<BudgetedBuffer<'_,u32,Building>>()),(1,size::<&mut BudgetedBuffer<'_,u32,Building>>()),(1,size::<LoanBuffer<'_,u32>>()),(1,size::<&BufferLayout<u32>>()),(2,size::<usize>()),(2,size::<&mut LoanBuffer<'_,u32>>()),(1,size::<&LoanBuffer<'_,u32>>()),(1,size::<Result<()>>()),(1,size::<bool>()),(4,size::<&mut[u32]>()),(1,size::<Result<(&mut[u32],&mut[u32])>>()),(1,size::<(&mut[u32],&mut[u32])>()),(2,size::<&mut[u32]>()),(1,size::<Result<(NaturalRef<'_>,NaturalRef<'_>)>>()),(1,size::<(NaturalRef<'_>,NaturalRef<'_>)>()),(2,size::<NaturalRef<'_>>()),(2,size::<&NaturalRef<'_>>()),(3,size::<Result<Ordering>>()),(3,size::<Ordering>()),(1,size::<Error>())],children)}
pub(super) const fn round(children:&[Option<u64>;14])->Option<u64> {frame(&[(4,size::<&[u32]>()),(1,size::<&CancellationState>()),(24,size::<u64>()),(1,size::<CancellationToken<'_>>()),(1,size::<Result<()>>()),(8,size::<usize>()),(1,size::<Option<u64>>()),(4,size::<Result<NaturalRef<'_>>>()),(4,size::<NaturalRef<'_>>()),(4,size::<&NaturalRef<'_>>()),(1,size::<Result<(NaturalCapacity,NaturalCapacity)>>()),(1,size::<(NaturalCapacity,NaturalCapacity)>()),(2,size::<NaturalCapacity>()),(2,size::<&NaturalCapacity>()),(1,size::<Result<BufferLayout<u32>>>()),(1,size::<BufferLayout<u32>>()),(1,size::<&BufferLayout<u32>>()),(1,size::<Result<u64>>()),(1,size::<bool>()),(1,size::<Result<ResourceLedger>>()),(1,size::<ResourceLedger>()),(1,size::<&ResourceLedger>()),(1,size::<Result<Ordering>>()),(1,size::<Out>()),(1,size::<Result<Out>>()),(1,size::<Error>())],children)}
pub(super) const fn split_cost(leaf:&Inputs)->Option<u64> {split(&[leaf.numeric,leaf.len,std_split(&[]),leaf.error])}
pub(super) const fn compute(leaf:&Inputs)->Option<u64> {
let loan=match &leaf.loan {Some(loan)=>loan,None=>return None};
let business=run(&[leaf.division,leaf.numeric,Some(loan.fill),Some(loan.mut_slice),Some(loan.len),leaf.layout_cap,split_cost(leaf),leaf.error]);
let finished=completion::finish(completion::decide(leaf.observe));
round(&[completion::make_token(),leaf.observe,leaf.len,size::<usize>(),leaf.to_u64,leaf.binary,leaf.division,leaf.numeric,leaf.layout_for,leaf.allocation,leaf.query03b,business,finished,leaf.error])
}
/// 仅const消费，整体Loan必须先Some，所有来源/尺寸/乘加严格传播。
/// O(1)，无申请或权限变化；完整E另加Runtime，不代机器栈/平台共享费用。
pub(super) const fn static_control()->Option<u64> {compute(&inputs())}
