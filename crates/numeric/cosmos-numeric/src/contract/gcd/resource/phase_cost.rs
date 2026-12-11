//! 六阶段完整参数、跨段槽及外层H/Q；未因借用结束减少源码对象覆盖。
use core::cmp::Ordering;
use cosmos_foundation::{CancellationState,CancellationToken,Error,Result};
use cosmos_memory::{BufferLayout,Building,LoanBuffer};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger};
use crate::{NaturalRef,NaturalCapacity};
use crate::cost::arithmetic::{frame,size};
use crate::contract::resource::cost as completion;
use super::{cost::{self,Inputs},host::Out};
const fn fill_parameters()->Option<u64> {frame(&[(1,size::<&ResourceLedger>()),(2,size::<BufferLayout<u32>>()),(1,size::<&CancellationState>()),(1,size::<CancellationToken<'_>>())],&[])}
const fn phase_parameters()->Option<u64> {frame(&[(1,size::<&ResourceLedger>()),(2,size::<&NaturalRef<'_>>()),(2,size::<&NaturalCapacity>()),(2,size::<BufferLayout<u32>>()),(1,size::<&CancellationState>()),(1,size::<CancellationToken<'_>>())],&[])}
const fn partial()->Option<u64> {frame(&[(1,size::<Result<BudgetedBuffer<'_,u32,Building>>>()),(1,size::<BudgetedBuffer<'_,u32,Building>>()),(1,size::<&mut BudgetedBuffer<'_,u32,Building>>()),(1,size::<LoanBuffer<'_,u32>>()),(1,size::<&BufferLayout<u32>>()),(3,size::<usize>()),(1,size::<bool>()),(2,size::<&mut LoanBuffer<'_,u32>>()),(2,size::<&LoanBuffer<'_,u32>>()),(1,size::<Result<()>>())],&[])}
const fn initialized()->Option<u64> {frame(&[(2,cost::owner_objects()),(4,size::<&mut[u32]>()),(1,size::<Result<(&mut[u32],&mut[u32],&mut[u32])>>()),(1,size::<(&mut[u32],&mut[u32],&mut[u32])>())],&[])}
const fn preflight()->Option<u64> {frame(&[(4,size::<&[u32]>()),(1,size::<Result<(u64,u64)>>()),(1,size::<(u64,u64)>()),(2,size::<u64>())],&[])}
const fn copies()->Option<u64> {frame(&[(2,size::<&[u32]>()),(2,size::<&mut[u32]>()),(2,size::<Result<usize>>()),(2,size::<usize>())],&[])}
const fn working()->Option<u64> {frame(&[(3,size::<&mut[u32]>()),(1,size::<Result<NaturalRef<'_>>>()),(1,size::<NaturalRef<'_>>()),(1,size::<&NaturalRef<'_>>()),(1,size::<&[u32]>())],&[])}
pub(super) const fn fill_g(c:&[Option<u64>;4])->Option<u64> {frame(&[(1,fill_parameters()),(1,partial()),(1,size::<Result<Ordering>>()),(1,size::<Error>())],c)}
pub(super) const fn fill_scratch(c:&[Option<u64>;4])->Option<u64> {
    // A_filled按真实G初始化对象另列，未借减法掩盖未知或新对象。
    frame(&[(1,fill_parameters()),(1,size::<Result<BudgetedBuffer<'_,u32,Building>>>()),(1,size::<BudgetedBuffer<'_,u32,Building>>()),(1,size::<&mut BudgetedBuffer<'_,u32,Building>>()),(1,size::<LoanBuffer<'_,u32>>()),(1,size::<&BufferLayout<u32>>()),(2,size::<usize>()),(1,size::<&mut LoanBuffer<'_,u32>>()),(1,size::<&LoanBuffer<'_,u32>>()),(1,size::<Result<()>>()),(1,size::<bool>()),(1,partial()),(1,size::<Result<Ordering>>()),(1,size::<Error>())],c)
}
pub(super) const fn initial_copy(c:&[Option<u64>;8])->Option<u64> {frame(&[(1,phase_parameters()),(1,initialized()),(1,preflight()),(1,size::<&[u32]>()),(1,size::<&mut[u32]>()),(1,size::<usize>()),(1,size::<&mut usize>()),(1,size::<Result<bool>>()),(1,size::<bool>()),(1,size::<Result<Ordering>>()),(1,size::<Error>())],c)}
pub(super) const fn rotation(c:&[Option<u64>;8])->Option<u64> {frame(&[(1,phase_parameters()),(1,initialized()),(1,preflight()),(1,copies()),(8,size::<&mut[u32]>()),(2,size::<&[u32]>()),(3,size::<Result<NaturalRef<'_>>>()),(2,size::<NaturalRef<'_>>()),(2,size::<&NaturalRef<'_>>()),(2,size::<Result<usize>>()),(1,size::<usize>()),(1,size::<Result<Ordering>>()),(1,size::<Error>())],c)}
pub(super) const fn final_copy(c:&[Option<u64>;8])->Option<u64> {frame(&[(1,phase_parameters()),(1,initialized()),(1,preflight()),(1,copies()),(1,working()),(1,size::<&mut[u32]>()),(1,size::<usize>()),(1,size::<&mut usize>()),(1,size::<Result<bool>>()),(1,size::<bool>()),(1,size::<Result<Ordering>>()),(1,size::<Error>())],c)}
pub(super) const fn finish(c:&[Option<u64>;8])->Option<u64> {frame(&[(1,phase_parameters()),(1,initialized()),(1,preflight()),(1,copies()),(1,working()),(1,size::<&mut[u32]>()),(1,size::<Result<usize>>()),(1,size::<usize>()),(1,size::<&[u32]>()),(1,size::<Result<NaturalRef<'_>>>()),(1,size::<Result<Ordering>>()),(1,size::<Error>())],c)}
pub(super) const fn round2(c:&[Option<u64>;14])->Option<u64> {frame(&[(2,size::<&[u32]>()),(1,size::<&CancellationState>()),(23,size::<u64>()),(1,size::<CancellationToken<'_>>()),(1,size::<Result<()>>()),(5,size::<usize>()),(1,size::<Option<u64>>()),(2,size::<Result<NaturalRef<'_>>>()),(2,size::<NaturalRef<'_>>()),(2,size::<&NaturalRef<'_>>()),(1,size::<Result<(NaturalCapacity,NaturalCapacity)>>()),(1,size::<(NaturalCapacity,NaturalCapacity)>()),(2,size::<NaturalCapacity>()),(2,size::<&NaturalCapacity>()),(1,size::<Result<BufferLayout<u32>>>()),(2,size::<BufferLayout<u32>>()),(2,size::<&BufferLayout<u32>>()),(1,size::<Result<u64>>()),(1,size::<bool>()),(1,size::<Result<ResourceLedger>>()),(1,size::<ResourceLedger>()),(1,size::<&ResourceLedger>()),(1,size::<Result<Ordering>>()),(1,size::<Out>()),(1,size::<Result<Out>>()),(1,size::<Error>())],c)}
pub(super) const fn parents(l:&Inputs)->[Option<u64>;6] {let loan=match &l.loan {Some(loan)=>loan,None=>return [None;6]};let fill=[Some(loan.fill),Some(loan.len),l.layout_capacity,l.error];let c=[l.gcd,l.numeric,Some(loan.fill),Some(loan.len),Some(loan.mut_slice),l.layout_capacity,cost::split_cost(l),l.error];[fill_g(&fill),fill_scratch(&fill),initial_copy(&c),rotation(&c),final_copy(&c),finish(&c)]}
pub(super) const fn compute(l:&Inputs)->Option<u64> {round2(&[completion::make_token(),l.observe,l.len,size::<usize>(),l.to_u64,l.binary,l.gcd,l.numeric,l.layout_new,l.layout_allocation,l.query03b,frame(&[],&parents(l)),completion::finish(completion::decide(l.observe)),l.error])}
/// 六阶段完整保守峰值；十二来源整体严格传播，只供const，不代机器栈。
pub(super) const fn static_control()->Option<u64> {compute(&cost::inputs())}
