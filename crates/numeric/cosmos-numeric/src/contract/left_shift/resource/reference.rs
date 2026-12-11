//! 普通宿主逐参数/局部/完整返回重建u128，旧可信叶只引用。

use core::cmp::Ordering;
use cosmos_foundation::{CancellationState,CancellationToken,Result,error_new_control_cost,checked_usize_to_u64_control_cost,checked_u64_binary_control_cost};
use cosmos_memory::{BufferLayout,Building,LoanBuffer,loan_control_costs,buffer_layout_allocation_bytes_control_cost,two_buffer_query_control_cost};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger,LedgerSnapshot};
use crate::{NaturalRef,NaturalCapacity};
use crate::cost::{contract::reference::{s,frame,model as old_model},left_shift_contract::reference::model as shl_model};
use super::host::Out;

pub(super) fn round_model(children:&[u128])->u128 {
    frame(&[2*s::<&[u32]>(),s::<&CancellationState>(),2*s::<u64>()],
        &[s::<CancellationToken<'_>>(),s::<Result<()>>(),4*s::<usize>(),s::<Option<u64>>(),16*s::<u64>(),
            2*s::<Result<NaturalRef<'_>>>(),2*s::<NaturalRef<'_>>(),2*s::<&NaturalRef<'_>>(),s::<Result<NaturalCapacity>>(),
            s::<NaturalCapacity>(),s::<&NaturalCapacity>(),s::<BufferLayout<u32>>(),s::<&BufferLayout<u32>>(),s::<Result<u64>>(),s::<bool>(),
            s::<Result<ResourceLedger>>(),s::<ResourceLedger>(),s::<&ResourceLedger>(),s::<Result<Ordering>>(),s::<Out>()],
        s::<Result<Out>>(),true,children)
}

pub(super) fn model()->[u128;4] {
    let old=old_model();let shl=shl_model();let loan=loan_control_costs::<u32>().unwrap();let error=error_new_control_cost().unwrap() as u128;
    let run=frame(&[s::<&ResourceLedger>(),2*s::<&NaturalRef<'_>>(),s::<u64>(),s::<&NaturalCapacity>(),s::<BufferLayout<u32>>(),s::<CancellationToken<'_>>()],
        &[s::<Result<BudgetedBuffer<'_,u32,Building>>>(),s::<BudgetedBuffer<'_,u32,Building>>(),s::<&mut BudgetedBuffer<'_,u32,Building>>(),
            s::<LoanBuffer<'_,u32>>(),2*s::<&mut LoanBuffer<'_,u32>>(),s::<&LoanBuffer<'_,u32>>(),2*s::<usize>(),s::<Result<()>>(),s::<bool>(),
            s::<&mut [u32]>(),s::<Result<NaturalRef<'_>>>(),s::<NaturalRef<'_>>(),s::<&NaturalRef<'_>>(),s::<Result<Ordering>>()],
        s::<Result<Ordering>>(),true,&[shl.all,old.all,loan.fill as u128,loan.mut_slice as u128,loan.len as u128,error]);
    let decide=frame(&[s::<Result<Ordering>>(),s::<CancellationToken<'_>>()],&[s::<Ordering>(),s::<Result<()>>()],s::<Result<Ordering>>(),true,&[old.observe]);
    let finish=frame(&[s::<&ResourceLedger>(),s::<Result<Ordering>>(),s::<CancellationToken<'_>>()],
        &[s::<Result<()>>(),s::<LedgerSnapshot>(),s::<Result<Ordering>>()],s::<Out>(),true,&[decide]);
    let make_token=frame(&[s::<&CancellationState>()],&[s::<Option<&CancellationState>>()],s::<CancellationToken<'_>>(),false,&[]);
    let round=round_model(&[make_token,old.observe,old.standard[2],s::<usize>(),checked_usize_to_u64_control_cost().unwrap() as u128,
        checked_u64_binary_control_cost().unwrap() as u128,shl.all,old.all,buffer_layout_allocation_bytes_control_cost::<u32>().unwrap() as u128,
        two_buffer_query_control_cost().unwrap() as u128,run,finish,error]);
    [run,decide,finish,round]
}
