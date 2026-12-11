//! 加法宿主完整 H/Q；Loan 七字段先整体 Some，再投影 fill/mut_slice/len。
//! 完成助手及 make_token/decide/finish 费用直接引用08B单一来源，无运行帧。

use core::cmp::Ordering;
use cosmos_foundation::{CancellationState, CancellationToken, Error, Result, error_new_control_cost,
    cancellation_token_control_cost, checked_usize_to_u64_control_cost, checked_u64_binary_control_cost};
use cosmos_memory::{BufferLayout, Building, LoanBuffer, LoanControlCosts, loan_control_costs,
    buffer_layout_allocation_bytes_control_cost, two_buffer_query_control_cost};
use cosmos_runtime::{BudgetedBuffer, ResourceLedger};
use crate::{NaturalRef, NaturalCapacity, natural_representation_control_cost, natural_addition_control_cost};
use crate::cost::{arithmetic::{frame,size}, common, standard};
use crate::contract::resource::cost as completion;
use super::host::Out;

pub(super) struct Inputs {
    pub(super) error: Option<u64>,
    pub(super) observe: Option<u64>,
    pub(super) len: Option<u64>,
    pub(super) numeric: Option<u64>,
    pub(super) addition: Option<u64>,
    pub(super) loan: Option<LoanControlCosts>,
    pub(super) to_u64: Option<u64>,
    pub(super) binary: Option<u64>,
    pub(super) allocation: Option<u64>,
    pub(super) query03b: Option<u64>,
}
pub(super) const fn inputs() -> Inputs {
    Inputs { error: error_new_control_cost(), observe: common::observe(cancellation_token_control_cost(),error_new_control_cost()),
        len: standard::len_cost(), numeric: natural_representation_control_cost(), addition: natural_addition_control_cost(),
        loan: loan_control_costs::<u32>(), to_u64: checked_usize_to_u64_control_cost(),
        binary: checked_u64_binary_control_cost(), allocation: buffer_layout_allocation_bytes_control_cost::<u32>(),
        query03b: two_buffer_query_control_cost() }
}
pub(super) const fn run(children: &[Option<u64>;6]) -> Option<u64> {
    frame(&[(1,size::<&ResourceLedger>()),(3,size::<&NaturalRef<'_>>()),(1,size::<&NaturalCapacity>()),
        (1,size::<BufferLayout<u32>>()),(1,size::<CancellationToken<'_>>()),
        (1,size::<Result<BudgetedBuffer<'_,u32,Building>>>()),(1,size::<BudgetedBuffer<'_,u32,Building>>()),
        (1,size::<&mut BudgetedBuffer<'_,u32,Building>>()),(1,size::<LoanBuffer<'_,u32>>()),
        (2,size::<&mut LoanBuffer<'_,u32>>()),(1,size::<&LoanBuffer<'_,u32>>()),(2,size::<usize>()),
        (1,size::<Result<()>>()),(1,size::<bool>()),(1,size::<&mut [u32]>()),
        (1,size::<Result<NaturalRef<'_>>>()),(1,size::<NaturalRef<'_>>()),(1,size::<&NaturalRef<'_>>()),
        (2,size::<Result<Ordering>>()),(1,size::<Error>())], children)
}
pub(super) const fn round(children: &[Option<u64>;13]) -> Option<u64> {
    frame(&[(3,size::<&[u32]>()),(1,size::<&CancellationState>()),(1,size::<u64>()),
        (1,size::<CancellationToken<'_>>()),(1,size::<Result<()>>()),(5,size::<usize>()),
        (1,size::<Option<u64>>()),(18,size::<u64>()),(3,size::<Result<NaturalRef<'_>>>()),
        (3,size::<NaturalRef<'_>>()),(3,size::<&NaturalRef<'_>>()),(1,size::<Result<NaturalCapacity>>()),
        (1,size::<NaturalCapacity>()),(1,size::<&NaturalCapacity>()),(1,size::<BufferLayout<u32>>()),
        (1,size::<&BufferLayout<u32>>()),(1,size::<Result<u64>>()),(1,size::<bool>()),
        (1,size::<Result<ResourceLedger>>()),(1,size::<ResourceLedger>()),(1,size::<&ResourceLedger>()),
        (1,size::<Result<Ordering>>()),(1,size::<Out>()),(1,size::<Result<Out>>()),(1,size::<Error>())], children)
}
pub(super) const fn compute(leaf: &Inputs) -> Option<u64> {
    match leaf.numeric { Some(_) => (), None => return None }
    let loan = match &leaf.loan { Some(loan) => loan, None => return None };
    let run = run(&[leaf.addition,leaf.numeric,Some(loan.fill),Some(loan.mut_slice),Some(loan.len),leaf.error]);
    let finish = completion::finish(completion::decide(leaf.observe));
    round(&[completion::make_token(),leaf.observe,leaf.len,size::<usize>(),leaf.to_u64,leaf.binary,
        leaf.addition,leaf.numeric,leaf.allocation,leaf.query03b,run,finish,leaf.error])
}

/// 只在 const 求值的静态宿主峰值；E 另加真实 Runtime 串行包络。
/// 任一完整来源未知、尺寸/乘加不可表示即 None，非机器栈/ABI证据。
/// 固定 O(1) 时间/空间，不申请、不生成实际 Loan 或账目权限。
pub(super) const fn static_control() -> Option<u64> { compute(&inputs()) }
