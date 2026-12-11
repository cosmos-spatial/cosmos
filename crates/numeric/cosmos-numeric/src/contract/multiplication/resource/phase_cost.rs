//! 四阶段完整H/Q；跨段保存槽均计，完成父仅为H_step的代数扩展。
use core::cmp::Ordering;
use cosmos_foundation::{CancellationState,CancellationToken,Error,Result};
use cosmos_memory::{BufferLayout,Building,LoanBuffer};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger};
use crate::{NaturalRef,NaturalCapacity};
use crate::cost::arithmetic::{frame,size};
use crate::contract::resource::cost as completion;
use super::host::Out;
use super::cost::{self,Inputs};
pub(super) const fn round(children:&[Option<u64>;13])->Option<u64> {
    frame(&[(2,size::<&[u32]>()),(1,size::<&CancellationState>()),(17,size::<u64>()),(1,size::<CancellationToken<'_>>()),(1,size::<Result<()>>()),(4,size::<usize>()),(1,size::<Option<u64>>()),(2,size::<Result<NaturalRef<'_>>>()),(2,size::<NaturalRef<'_>>()),(2,size::<&NaturalRef<'_>>()),(1,size::<Result<NaturalCapacity>>()),(1,size::<NaturalCapacity>()),(1,size::<&NaturalCapacity>()),(1,size::<BufferLayout<u32>>()),(1,size::<&BufferLayout<u32>>()),(1,size::<Result<u64>>()),(1,size::<bool>()),(1,size::<Result<ResourceLedger>>()),(1,size::<ResourceLedger>()),(1,size::<&ResourceLedger>()),(1,size::<Result<Ordering>>()),(1,size::<Out>()),(1,size::<Result<Out>>()),(1,size::<Error>())],children)
}
pub(super) const fn fill(children:&[Option<u64>;4])->Option<u64> {
    frame(&[(1,size::<&ResourceLedger>()),(1,size::<&NaturalCapacity>()),(1,size::<BufferLayout<u32>>()),(1,size::<&CancellationState>()),(1,size::<CancellationToken<'_>>()),(1,size::<Result<BudgetedBuffer<'_,u32,Building>>>()),(1,size::<BudgetedBuffer<'_,u32,Building>>()),(1,size::<&mut BudgetedBuffer<'_,u32,Building>>()),(1,size::<LoanBuffer<'_,u32>>()),(2,size::<&mut LoanBuffer<'_,u32>>()),(2,size::<&LoanBuffer<'_,u32>>()),(3,size::<usize>()),(1,size::<Result<()>>()),(1,size::<Result<Ordering>>()),(1,size::<Error>())],children)
}
pub(super) const fn clear(children:&[Option<u64>;6])->Option<u64> {
    frame(&[(1,size::<&ResourceLedger>()),(1,size::<&NaturalCapacity>()),(1,size::<BufferLayout<u32>>()),(1,size::<&CancellationState>()),(1,size::<CancellationToken<'_>>()),(1,size::<Result<BudgetedBuffer<'_,u32,Building>>>()),(1,size::<BudgetedBuffer<'_,u32,Building>>()),(1,size::<&mut BudgetedBuffer<'_,u32,Building>>()),(1,size::<LoanBuffer<'_,u32>>()),(2,size::<&mut LoanBuffer<'_,u32>>()),(1,size::<&LoanBuffer<'_,u32>>()),(2,size::<&NaturalRef<'_>>()),(5,size::<usize>()),(1,size::<u64>()),(2,size::<bool>()),(1,size::<Result<()>>()),(2,size::<&mut [u32]>()),(1,size::<&[u32]>()),(1,size::<Result<(u64,usize,usize)>>()),(1,size::<(u64,usize,usize)>()),(1,size::<&mut usize>()),(1,size::<Result<bool>>()),(1,size::<Result<Ordering>>()),(1,size::<Error>())],children)
}
pub(super) const fn step(children:&[Option<u64>;6])->Option<u64> {
    frame(&[(1,size::<&ResourceLedger>()),(1,size::<&NaturalCapacity>()),(1,size::<BufferLayout<u32>>()),(1,size::<&CancellationState>()),(1,size::<CancellationToken<'_>>()),(1,size::<Result<BudgetedBuffer<'_,u32,Building>>>()),(1,size::<BudgetedBuffer<'_,u32,Building>>()),(1,size::<&mut BudgetedBuffer<'_,u32,Building>>()),(1,size::<LoanBuffer<'_,u32>>()),(2,size::<&mut LoanBuffer<'_,u32>>()),(1,size::<&LoanBuffer<'_,u32>>()),(2,size::<&NaturalRef<'_>>()),(8,size::<usize>()),(2,size::<u64>()),(3,size::<bool>()),(1,size::<Result<()>>()),(3,size::<&mut [u32]>()),(3,size::<&[u32]>()),(1,size::<Result<(u64,usize,usize)>>()),(1,size::<(u64,usize,usize)>()),(3,size::<&mut usize>()),(1,size::<&mut u64>()),(2,size::<Result<bool>>()),(1,size::<Result<Ordering>>()),(1,size::<Error>())],children)
}

pub(super) const fn finish(children:&[Option<u64>;6])->Option<u64> {
    frame(&[(5,size::<bool>()),(1,size::<&mut[u32]>()),(1,size::<Result<NaturalRef<'_>>>())],&[step(children)])
}
pub(super) const fn compute(leaf:&Inputs)->Option<u64> {
    let loan=match &leaf.loan {Some(loan)=>loan,None=>return None};
    let children=[leaf.multiplication,leaf.numeric,Some(loan.fill),Some(loan.mut_slice),Some(loan.len),leaf.error];
    let business=frame(&[],&[fill(&[leaf.numeric,Some(loan.fill),Some(loan.len),leaf.error]),clear(&children),step(&children),finish(&children)]);
    let finished=completion::finish(completion::decide(leaf.observe));
    round(&[completion::make_token(),leaf.observe,leaf.len,size::<usize>(),leaf.to_u64,leaf.binary,
        leaf.multiplication,leaf.numeric,leaf.allocation,leaf.query03b,business,finished,leaf.error])
}
/// 仅const消费；整体Loan先Some再投影，四阶段/完整返回/未知均不得抵扣。
/// 固定O(1)时间/空间，无申请或权限变化，不替代机器栈证明。
pub(super) const fn static_control()->Option<u64> {compute(&cost::inputs())}
