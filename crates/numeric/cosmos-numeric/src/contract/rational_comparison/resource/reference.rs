//! 独立 u128 按普通宿主参数、局部、完整返回及直接来源重建，不读新宿主报价。
use core::cmp::Ordering;
use cosmos_foundation::{CancellationState,CancellationToken,Result,error_new_control_cost,
    checked_usize_to_u64_control_cost,checked_u64_binary_control_cost};
use cosmos_memory::{BufferLayout,Building,LoanBuffer,loan_control_costs,
    buffer_layout_allocation_bytes_control_cost,buffer_layout_for_capacity_control_cost,
    buffer_layout_capacity_control_cost,two_buffer_query_control_cost};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger};
use crate::{RationalRef,NaturalCapacity};
use crate::cost::{contract::reference::{s,frame,model as old_model},
    rational_comparison_contract::reference::model as comparison_model};
use super::host::Out;
type Pair<'a> = (&'a mut[u32],&'a mut[u32]);
type CC=(NaturalCapacity,NaturalCapacity);
fn completion()->[u128;2] {
    let old=old_model();
    let token=frame(&[s::<&CancellationState>()],&[s::<Option<&CancellationState>>()],s::<CancellationToken<'_>>(),false,&[]);
    let decide=frame(&[s::<Result<Ordering>>(),s::<CancellationToken<'_>>()],&[s::<Ordering>(),s::<Result<()>>()],s::<Result<Ordering>>(),true,&[old.observe]);
    let finish=frame(&[s::<&ResourceLedger>(),s::<Result<Ordering>>(),s::<CancellationToken<'_>>()],
        &[s::<Result<()>>(),s::<cosmos_runtime::LedgerSnapshot>(),s::<Result<Ordering>>()],s::<Out>(),true,&[decide]);
    [token,finish]
}
pub(super) fn model()->[u128;5] {
    let old=old_model();let comparison=comparison_model();let loan=loan_control_costs::<u32>().unwrap();
    let error=error_new_control_cost().unwrap() as u128;
    let std_split=frame(&[s::<&mut[u32]>(),s::<usize>()],&[],s::<Option<Pair<'_>>>(),false,&[]);
    let split=frame(&[s::<&mut[u32]>(),2*s::<&NaturalCapacity>()],
        &[4*s::<usize>(),2*s::<bool>(),s::<&mut[u32]>(),s::<Option<Pair<'_>>>(),s::<Pair<'_>>(),
            2*s::<&mut[u32]>(),s::<Pair<'_>>()],s::<Result<Pair<'_>>>(),true,&[old.all,old.standard[2],std_split,error]);
    let run=frame(&[s::<&ResourceLedger>(),2*s::<&RationalRef<'_,'_>>(),2*s::<&NaturalCapacity>(),
            s::<BufferLayout<u32>>(),s::<CancellationToken<'_>>()],
        &[s::<Result<BudgetedBuffer<'_,u32,Building>>>(),s::<BudgetedBuffer<'_,u32,Building>>(),
            s::<&mut BudgetedBuffer<'_,u32,Building>>(),s::<LoanBuffer<'_,u32>>(),s::<&BufferLayout<u32>>(),
            2*s::<usize>(),2*s::<&mut LoanBuffer<'_,u32>>(),s::<&LoanBuffer<'_,u32>>(),s::<Result<()>>(),
            s::<bool>(),6*s::<&mut[u32]>(),s::<Result<Pair<'_>>>(),s::<Pair<'_>>(),s::<Result<Ordering>>()],
        s::<Result<Ordering>>(),true,&[comparison.all,old.all,loan.fill as u128,loan.mut_slice as u128,
            loan.len as u128,buffer_layout_capacity_control_cost::<u32>().unwrap() as u128,split,error]);
    let finish=completion();
    let held=round(&[]);
    let total=round(&[finish[0],old.observe,s::<usize>(),checked_usize_to_u64_control_cost().unwrap() as u128,
        checked_u64_binary_control_cost().unwrap() as u128,comparison.all,old.all,
        buffer_layout_for_capacity_control_cost::<u32>().unwrap() as u128,
        buffer_layout_allocation_bytes_control_cost::<u32>().unwrap() as u128,
        two_buffer_query_control_cost().unwrap() as u128,run,finish[1],error]);
    [std_split,split,run,held,total]
}
fn round(children:&[u128])->u128 {
    frame(&[2*s::<RationalRef<'_,'_>>(),4*s::<usize>(),s::<&CancellationState>(),s::<u64>()],
        &[s::<CancellationToken<'_>>(),s::<Result<()>>(),4*s::<usize>(),23*s::<u64>(),s::<Option<u64>>(),
            2*s::<&RationalRef<'_,'_>>(),s::<Result<CC>>(),s::<CC>(),2*s::<NaturalCapacity>(),2*s::<&NaturalCapacity>(),
            s::<Result<BufferLayout<u32>>>(),s::<BufferLayout<u32>>(),s::<&BufferLayout<u32>>(),s::<Result<u64>>(),
            s::<bool>(),s::<Result<ResourceLedger>>(),s::<ResourceLedger>(),s::<&ResourceLedger>(),s::<Result<Ordering>>(),s::<Out>()],
        s::<Result<Out>>(),true,children)
}
