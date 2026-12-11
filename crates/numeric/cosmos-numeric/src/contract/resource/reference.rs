//! 独立 u128 宿主参考；只复用已批准叶及独立 numeric 参考，不读取新增报价。

use core::cmp::Ordering;
use cosmos_foundation::{CancellationState,CancellationToken,Result,error_new_control_cost,
    checked_usize_to_u64_control_cost,checked_u64_binary_control_cost};
use cosmos_memory::{BufferLayout,Building,LoanBuffer,loan_control_costs,
    buffer_layout_allocation_bytes_control_cost,two_buffer_query_control_cost};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger,LedgerSnapshot};
use crate::{NaturalRef,NaturalCapacity};
use crate::cost::contract::reference::{s,frame,model as numeric};
use super::host::Out;

pub(super) fn model() -> [u128;6] {
    let numeric = numeric();
    let loan = loan_control_costs::<u32>().unwrap();
    let error = error_new_control_cost().unwrap() as u128;
    let copy_step = frame(&[s::<&[u32]>(),s::<&mut LoanBuffer<'_,u32>>(),s::<&mut usize>(),s::<CancellationToken<'_>>()],
        &[s::<Result<()>>(),s::<Result<()>>(),7*s::<usize>(),4*s::<bool>(),s::<Result<u32>>(),s::<u32>()],
        s::<Result<bool>>(),true,&[numeric.observe,numeric.standard[2],numeric.read,loan.append as u128,error]);
    let copy = frame(&[s::<&[u32]>(),s::<&mut LoanBuffer<'_,u32>>(),s::<CancellationToken<'_>>()],
        &[s::<usize>(),s::<&mut usize>(),s::<Result<bool>>(),s::<bool>()],s::<Result<()>>(),true,&[copy_step]);
    let run = frame(&[s::<&ResourceLedger>(),s::<&[u32]>(),s::<&[u32]>(),s::<BufferLayout<u32>>(),s::<CancellationToken<'_>>()],
        &[s::<Result<BudgetedBuffer<'_,u32,Building>>>(),s::<BudgetedBuffer<'_,u32,Building>>(),s::<LoanBuffer<'_,u32>>(),
            s::<&mut BudgetedBuffer<'_,u32,Building>>(),s::<&mut LoanBuffer<'_,u32>>(),s::<&LoanBuffer<'_,u32>>(),
            s::<&NaturalRef<'_>>(),s::<&NaturalRef<'_>>(),s::<Result<()>>(),s::<usize>(),s::<usize>(),s::<bool>(),
            s::<&[u32]>(),s::<Result<NaturalRef<'_>>>(),s::<Result<NaturalRef<'_>>>(),
            s::<NaturalRef<'_>>(),s::<NaturalRef<'_>>(),s::<Result<Ordering>>()],
        s::<Result<Ordering>>(),true,&[copy,numeric.all,loan.len as u128,loan.slice as u128]);
    let decide = frame(&[s::<Result<Ordering>>(),s::<CancellationToken<'_>>()],
        &[s::<Ordering>(),s::<Result<()>>()],s::<Result<Ordering>>(),true,&[numeric.observe]);
    let finish = frame(&[s::<&ResourceLedger>(),s::<Result<Ordering>>(),s::<CancellationToken<'_>>()],
        &[s::<Result<()>>(),s::<LedgerSnapshot>(),s::<Result<Ordering>>()],s::<Out>(),true,&[decide]);
    let make_token = frame(&[s::<&CancellationState>()],&[s::<Option<&CancellationState>>()],
        s::<CancellationToken<'_>>(),false,&[]);
    let round = frame(&[s::<&[u32]>(),s::<&[u32]>(),s::<&CancellationState>(),s::<u64>()],
        &[s::<CancellationToken<'_>>(),s::<Result<()>>(),5*s::<usize>(),s::<Option<u64>>(),18*s::<u64>(),
            3*s::<bool>(),s::<Result<NaturalCapacity>>(),s::<NaturalCapacity>(),s::<BufferLayout<u32>>(),
            s::<Result<u64>>(),s::<Result<ResourceLedger>>(),s::<ResourceLedger>(),s::<&ResourceLedger>(),
            s::<Result<Ordering>>(),s::<Out>()],s::<Result<Out>>(),true,
        &[make_token,numeric.observe,numeric.standard[2],s::<usize>(),
            checked_usize_to_u64_control_cost().unwrap() as u128,checked_u64_binary_control_cost().unwrap() as u128,
            numeric.all,buffer_layout_allocation_bytes_control_cost::<u32>().unwrap() as u128,
            two_buffer_query_control_cost().unwrap() as u128,run,finish,error]);
    [copy_step,copy,run,decide,finish,round]
}
