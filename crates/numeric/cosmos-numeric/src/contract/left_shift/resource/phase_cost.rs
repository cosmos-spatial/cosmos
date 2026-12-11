//! 三个真实阶段helper的参数/保留槽及独立阶段包络。

use core::cmp::Ordering;
use cosmos_foundation::{CancellationState,CancellationToken,Error,Result};
use cosmos_memory::{BufferLayout,Building,LoanBuffer};
use cosmos_runtime::{ResourceLedger,BudgetedBuffer};
use crate::{NaturalRef,NaturalCapacity};
use crate::cost::arithmetic::{frame,size};
use crate::contract::resource::cost as completion;
use super::cost::{self,Inputs};

pub(super) const fn fill(children:&[Option<u64>;4])->Option<u64> {
    frame(&[(1,size::<&ResourceLedger>()),(1,size::<&NaturalCapacity>()),(1,size::<BufferLayout<u32>>()),
        (1,size::<&CancellationState>()),(1,size::<CancellationToken<'_>>()),
        (1,size::<Result<BudgetedBuffer<'_,u32,Building>>>()),(1,size::<BudgetedBuffer<'_,u32,Building>>()),
        (1,size::<&mut BudgetedBuffer<'_,u32,Building>>()),(1,size::<LoanBuffer<'_,u32>>()),
        (2,size::<&mut LoanBuffer<'_,u32>>()),(2,size::<&LoanBuffer<'_,u32>>()),(3,size::<usize>()),
        (1,size::<Result<()>>()),(1,size::<Result<Ordering>>()),(1,size::<Error>())],children)
}
pub(super) const fn step(children:&[Option<u64>;6])->Option<u64> {
    frame(&[(1,size::<&ResourceLedger>()),(1,size::<&NaturalRef<'_>>()),(1,size::<u64>()),
        (1,size::<&NaturalCapacity>()),(1,size::<BufferLayout<u32>>()),(1,size::<&CancellationState>()),
        (1,size::<CancellationToken<'_>>()),(1,size::<Result<BudgetedBuffer<'_,u32,Building>>>()),
        (1,size::<BudgetedBuffer<'_,u32,Building>>()),(1,size::<&mut BudgetedBuffer<'_,u32,Building>>()),
        (1,size::<LoanBuffer<'_,u32>>()),(2,size::<&mut LoanBuffer<'_,u32>>()),(1,size::<&LoanBuffer<'_,u32>>()),
        (2,size::<&mut [u32]>()),(2,size::<&[u32]>()),(1,size::<Result<()>>()),(1,size::<Result<u64>>()),
        (4,size::<u64>()),(9,size::<usize>()),(1,size::<u32>()),(5,size::<bool>()),(1,size::<Option<usize>>()),
        (2,size::<&mut usize>()),(1,size::<&mut u64>()),(1,size::<Result<bool>>()),
        (1,size::<Result<Ordering>>()),(1,size::<Error>())],children)
}
pub(super) const fn finish(children:&[Option<u64>;6])->Option<u64> {
    frame(&[(1,size::<&mut [u32]>()),(1,size::<Result<NaturalRef<'_>>>())],&[step(children)])
}
pub(super) const fn compute(leaf:&Inputs)->Option<u64> {
    let loan=match &leaf.loan {Some(loan)=>loan,None=>return None};
    let children=[leaf.shl,leaf.numeric,Some(loan.fill),Some(loan.mut_slice),Some(loan.len),leaf.error];
    let business=frame(&[],&[cost::run(&children),fill(&[leaf.numeric,Some(loan.fill),Some(loan.len),leaf.error]),step(&children),finish(&children)]);
    let completed=completion::finish(completion::decide(leaf.observe));
    cost::round(&[completion::make_token(),leaf.observe,leaf.len,size::<usize>(),leaf.to_u64,leaf.binary,
        leaf.shl,leaf.numeric,leaf.allocation,leaf.query03b,business,completed,leaf.error])
}

/// 阶段外层保持普通H_round，各阶段父槽单独加子链，不抵扣生产子槽。
/// 只供const消费，任必需None/尺寸/算术超限传播；无运行或权限副作用。
pub(super) const fn static_control()->Option<u64> {compute(&cost::inputs())}
