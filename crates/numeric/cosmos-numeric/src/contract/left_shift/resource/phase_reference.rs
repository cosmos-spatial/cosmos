//! 三阶段完整参数和跨调用槽独立重建，不拿新阶段总价当expected。

use core::cmp::Ordering;
use cosmos_foundation::{CancellationState,CancellationToken,Result,error_new_control_cost,checked_usize_to_u64_control_cost,checked_u64_binary_control_cost};
use cosmos_memory::{BufferLayout,Building,LoanBuffer,loan_control_costs,buffer_layout_allocation_bytes_control_cost,two_buffer_query_control_cost};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger};
use crate::{NaturalRef,NaturalCapacity};
use crate::cost::{contract::reference::{s,frame,model as old_model},left_shift_contract::reference::model as shl_model};
use super::reference;

pub(super) fn model()->[u128;4] {
    let old=old_model();let shl=shl_model();let ordinary=reference::model();let loan=loan_control_costs::<u32>().unwrap();let error=error_new_control_cost().unwrap() as u128;
    let fill=frame(&[s::<&ResourceLedger>(),s::<&NaturalCapacity>(),s::<BufferLayout<u32>>(),s::<&CancellationState>(),s::<CancellationToken<'_>>()],
        &[s::<Result<BudgetedBuffer<'_,u32,Building>>>(),s::<BudgetedBuffer<'_,u32,Building>>(),s::<&mut BudgetedBuffer<'_,u32,Building>>(),
            s::<LoanBuffer<'_,u32>>(),2*s::<&mut LoanBuffer<'_,u32>>(),2*s::<&LoanBuffer<'_,u32>>(),3*s::<usize>(),s::<Result<()>>()],
        s::<Result<Ordering>>(),true,&[old.all,loan.fill as u128,loan.len as u128,error]);
    let step=frame(&[s::<&ResourceLedger>(),s::<&NaturalRef<'_>>(),s::<u64>(),s::<&NaturalCapacity>(),s::<BufferLayout<u32>>(),s::<&CancellationState>(),s::<CancellationToken<'_>>()],
        &[s::<Result<BudgetedBuffer<'_,u32,Building>>>(),s::<BudgetedBuffer<'_,u32,Building>>(),s::<&mut BudgetedBuffer<'_,u32,Building>>(),
            s::<LoanBuffer<'_,u32>>(),2*s::<&mut LoanBuffer<'_,u32>>(),s::<&LoanBuffer<'_,u32>>(),2*s::<&mut [u32]>(),2*s::<&[u32]>(),
            s::<Result<()>>(),s::<Result<u64>>(),4*s::<u64>(),9*s::<usize>(),s::<u32>(),5*s::<bool>(),s::<Option<usize>>(),
            2*s::<&mut usize>(),s::<&mut u64>(),s::<Result<bool>>()],s::<Result<Ordering>>(),true,
        &[shl.all,old.all,loan.fill as u128,loan.mut_slice as u128,loan.len as u128,error]);
    let finish=step+s::<&mut [u32]>()+s::<Result<NaturalRef<'_>>>();
    let make_token=frame(&[s::<&CancellationState>()],&[s::<Option<&CancellationState>>()],s::<CancellationToken<'_>>(),false,&[]);
    let phase=reference::round_model(&[make_token,old.observe,old.standard[2],s::<usize>(),checked_usize_to_u64_control_cost().unwrap() as u128,
        checked_u64_binary_control_cost().unwrap() as u128,shl.all,old.all,buffer_layout_allocation_bytes_control_cost::<u32>().unwrap() as u128,
        two_buffer_query_control_cost().unwrap() as u128,ordinary[0],fill,step,finish,ordinary[2],error]);
    [fill,step,finish,phase]
}
