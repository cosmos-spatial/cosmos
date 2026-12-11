//! 六个宿主完整父帧与真实 Runtime 包络的组合；只在 const 求值。
//! 全 Loan 七字段来源先整体成功，再投影 append/len/slice；未知不填零。

use core::cmp::Ordering;
use cosmos_foundation::{CancellationState,CancellationToken,Error,Result,error_new_control_cost,
    cancellation_token_control_cost,checked_usize_to_u64_control_cost,checked_u64_binary_control_cost};
use cosmos_memory::{BufferLayout,Building,LoanBuffer,LoanControlCosts,loan_control_costs,
    buffer_layout_allocation_bytes_control_cost,two_buffer_query_control_cost};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger,LedgerSnapshot};
use crate::{NaturalRef,NaturalCapacity,natural_representation_control_cost};
use crate::cost::{arithmetic::{frame,size},common,standard};
use super::host::Out;

pub(super) struct Inputs {
    pub(super) error: Option<u64>,
    pub(super) observe: Option<u64>,
    pub(super) read: Option<u64>,
    pub(super) len: Option<u64>,
    pub(super) numeric: Option<u64>,
    pub(super) loan: Option<LoanControlCosts>,
    pub(super) to_u64: Option<u64>,
    pub(super) binary: Option<u64>,
    pub(super) allocation: Option<u64>,
    pub(super) query03b: Option<u64>,
}

pub(super) const fn inputs() -> Inputs {
    Inputs { error: error_new_control_cost(),
        observe: common::observe(cancellation_token_control_cost(),error_new_control_cost()),
        read: common::read(standard::get_cost(),error_new_control_cost()), len: standard::len_cost(),
        numeric: natural_representation_control_cost(), loan: loan_control_costs::<u32>(),
        to_u64: checked_usize_to_u64_control_cost(), binary: checked_u64_binary_control_cost(),
        allocation: buffer_layout_allocation_bytes_control_cost::<u32>(), query03b: two_buffer_query_control_cost() }
}

pub(in crate::contract) const fn make_token() -> Option<u64> {
    frame(&[(1,size::<&CancellationState>()),(1,size::<Option<&CancellationState>>()),
        (1,size::<CancellationToken<'_>>())], &[])
}

pub(super) const fn copy_step(children: &[Option<u64>;5]) -> Option<u64> {
    frame(&[(1,size::<&[u32]>()),(1,size::<&mut LoanBuffer<'_,u32>>()),
        (1,size::<&mut usize>()),(1,size::<CancellationToken<'_>>()),(2,size::<Result<()>>()),
        (7,size::<usize>()),(4,size::<bool>()),(1,size::<Result<u32>>()),(1,size::<u32>()),
        (1,size::<Result<bool>>()),(1,size::<Error>())], children)
}

pub(super) const fn copy(child: Option<u64>) -> Option<u64> {
    frame(&[(1,size::<&[u32]>()),(1,size::<&mut LoanBuffer<'_,u32>>()),
        (1,size::<CancellationToken<'_>>()),(1,size::<usize>()),(1,size::<&mut usize>()),
        (1,size::<Result<bool>>()),(1,size::<bool>()),(1,size::<Result<()>>()),(1,size::<Error>())], &[child])
}

pub(super) const fn run(children: &[Option<u64>;4]) -> Option<u64> {
    frame(&[(2,size::<&[u32]>()),(1,size::<BufferLayout<u32>>()),(1,size::<&ResourceLedger>()),
        (1,size::<CancellationToken<'_>>()),(1,size::<Result<BudgetedBuffer<'_,u32,Building>>>()),
        (1,size::<BudgetedBuffer<'_,u32,Building>>()),(1,size::<LoanBuffer<'_,u32>>()),
        (1,size::<&mut BudgetedBuffer<'_,u32,Building>>()),(1,size::<&mut LoanBuffer<'_,u32>>()),
        (1,size::<&LoanBuffer<'_,u32>>()),(2,size::<&NaturalRef<'_>>()),(1,size::<Result<()>>()),
        (2,size::<usize>()),(1,size::<bool>()),(1,size::<&[u32]>()),
        (2,size::<Result<NaturalRef<'_>>>()),(2,size::<NaturalRef<'_>>()),
        (2,size::<Result<Ordering>>()),(1,size::<Error>())], children)
}

pub(in crate::contract) const fn decide(observe: Option<u64>) -> Option<u64> {
    frame(&[(2,size::<Result<Ordering>>()),(1,size::<CancellationToken<'_>>()),
        (1,size::<Ordering>()),(1,size::<Result<()>>()),(1,size::<Error>())], &[observe])
}

pub(in crate::contract) const fn finish(decide: Option<u64>) -> Option<u64> {
    frame(&[(1,size::<&ResourceLedger>()),(2,size::<Result<Ordering>>()),
        (1,size::<CancellationToken<'_>>()),(1,size::<Result<()>>()),(1,size::<LedgerSnapshot>()),
        (1,size::<Out>()),(1,size::<Error>())], &[decide])
}

pub(super) const fn round(children: &[Option<u64>;12]) -> Option<u64> {
    frame(&[(2,size::<&[u32]>()),(1,size::<&CancellationState>()),(1,size::<u64>()),
        (1,size::<CancellationToken<'_>>()),(1,size::<Result<()>>()),(5,size::<usize>()),
        (1,size::<Option<u64>>()),(18,size::<u64>()),(3,size::<bool>()),
        (1,size::<Result<NaturalCapacity>>()),(1,size::<NaturalCapacity>()),
        (1,size::<BufferLayout<u32>>()),(1,size::<Result<u64>>()),(1,size::<Result<ResourceLedger>>()),
        (1,size::<ResourceLedger>()),(1,size::<&ResourceLedger>()),(1,size::<Result<Ordering>>()),
        (1,size::<Out>()),(1,size::<Result<Out>>()),(1,size::<Error>())], children)
}

pub(super) const fn compute(leaf: &Inputs) -> Option<u64> {
    let loan = match &leaf.loan { Some(loan) => loan, None => return None };
    let step = copy_step(&[leaf.observe,leaf.len,leaf.read,Some(loan.append),leaf.error]);
    let copy = copy(step);
    let run = run(&[copy,leaf.numeric,Some(loan.len),Some(loan.slice)]);
    let finish = finish(decide(leaf.observe));
    round(&[make_token(),leaf.observe,leaf.len,size::<usize>(),leaf.to_u64,leaf.binary,
        leaf.numeric,leaf.allocation,leaf.query03b,run,finish,leaf.error])
}

/// C_static 只覆盖新增宿主及其直接子链，E 另加真实 max(M03B32,K32)。
/// 完整 Loan 先整体成功；任一必需 None/乘加溢出使整个静态报价未知。
/// 固定 O(1) 时间/空间，无申请或实际状态；只能 const 消费，非机器栈证据。
pub(super) const fn static_control() -> Option<u64> { compute(&inputs()) }
