//! 独立普通宿主参考，参数/局部/完整返回分组，不消费本包生产报价。
use core::cmp::Ordering;
use cosmos_foundation::{CancellationState,CancellationToken,Result,error_new_control_cost,checked_usize_to_u64_control_cost,checked_u64_binary_control_cost};
use cosmos_memory::{BufferLayout,Building,LoanBuffer,loan_control_costs,buffer_layout_allocation_bytes_control_cost,buffer_layout_for_capacity_control_cost,buffer_layout_capacity_control_cost,two_buffer_query_control_cost};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger,LedgerSnapshot};
use crate::{NaturalRef,NaturalCapacity};
use crate::cost::{contract::reference::{s,frame,model as old_model},division_contract::reference::model as div_model};
use super::host::Out;

/// 已有唯一完成体三个薄父，仍独立按实际形参/局部/返回列全。
pub(super) fn completion()->[u128;2] {
    let old=old_model();
    let token=frame(&[s::<&CancellationState>()],&[s::<Option<&CancellationState>>()],s::<CancellationToken<'_>>(),false,&[]);
    let decide=frame(&[s::<Result<Ordering>>(),s::<CancellationToken<'_>>()],&[s::<Ordering>(),s::<Result<()>>()],s::<Result<Ordering>>(),true,&[old.observe]);
    let finish=frame(&[s::<&ResourceLedger>(),s::<Result<Ordering>>(),s::<CancellationToken<'_>>()],&[s::<Result<()>>(),s::<LedgerSnapshot>(),s::<Result<Ordering>>()],s::<Out>(),true,&[decide]);
    [token,finish]
}
pub(super) fn model()->[u128;5] {
    let old=old_model(); let division=div_model(); let loan=loan_control_costs::<u32>().unwrap(); let error=error_new_control_cost().unwrap() as u128;
    let std_split=frame(&[s::<&mut[u32]>(),s::<usize>()],&[],s::<Option<(&mut[u32],&mut[u32])>>(),false,&[]);
    let split=frame(&[s::<&mut[u32]>(),2*s::<&NaturalCapacity>()],&[4*s::<usize>(),2*s::<bool>(),s::<&mut[u32]>(),s::<Option<(&mut[u32],&mut[u32])>>(),s::<(&mut[u32],&mut[u32])>(),2*s::<&mut[u32]>(),s::<(&mut[u32],&mut[u32])>()],s::<Result<(&mut[u32],&mut[u32])>>(),true,&[old.all,old.standard[2],std_split,error]);
    let run=frame(&[s::<&ResourceLedger>(),4*s::<&NaturalRef<'_>>(),2*s::<&NaturalCapacity>(),s::<BufferLayout<u32>>(),s::<CancellationToken<'_>>()],
        &[s::<Result<BudgetedBuffer<'_,u32,Building>>>(),s::<BudgetedBuffer<'_,u32,Building>>(),s::<&mut BudgetedBuffer<'_,u32,Building>>(),s::<LoanBuffer<'_,u32>>(),s::<&BufferLayout<u32>>(),2*s::<usize>(),2*s::<&mut LoanBuffer<'_,u32>>(),s::<&LoanBuffer<'_,u32>>(),s::<Result<()>>(),s::<bool>(),4*s::<&mut[u32]>(),s::<Result<(&mut[u32],&mut[u32])>>(),s::<(&mut[u32],&mut[u32])>(),2*s::<&mut[u32]>(),s::<Result<(NaturalRef<'_>,NaturalRef<'_>)>>(),s::<(NaturalRef<'_>,NaturalRef<'_>)>(),2*s::<NaturalRef<'_>>(),2*s::<&NaturalRef<'_>>(),2*s::<Result<Ordering>>(),3*s::<Ordering>()],
        s::<Result<Ordering>>(),true,&[division.all,old.all,loan.fill as u128,loan.mut_slice as u128,loan.len as u128,buffer_layout_capacity_control_cost::<u32>().unwrap() as u128,split,error]);
    let completion=completion();
    let round=round_model(&[]);
    let total=round_model(&[completion[0],old.observe,old.standard[2],s::<usize>(),checked_usize_to_u64_control_cost().unwrap() as u128,checked_u64_binary_control_cost().unwrap() as u128,division.all,old.all,buffer_layout_for_capacity_control_cost::<u32>().unwrap() as u128,buffer_layout_allocation_bytes_control_cost::<u32>().unwrap() as u128,two_buffer_query_control_cost().unwrap() as u128,run,completion[1],error]);
    [std_split,split,run,round,total]
}
fn round_model(children:&[u128])->u128 {
    frame(&[4*s::<&[u32]>(),s::<&CancellationState>(),s::<u64>()],
        &[s::<CancellationToken<'_>>(),s::<Result<()>>(),8*s::<usize>(),s::<Option<u64>>(),23*s::<u64>(),4*s::<Result<NaturalRef<'_>>>(),4*s::<NaturalRef<'_>>(),4*s::<&NaturalRef<'_>>(),s::<Result<(NaturalCapacity,NaturalCapacity)>>(),s::<(NaturalCapacity,NaturalCapacity)>(),2*s::<NaturalCapacity>(),2*s::<&NaturalCapacity>(),s::<Result<BufferLayout<u32>>>(),s::<BufferLayout<u32>>(),s::<&BufferLayout<u32>>(),s::<Result<u64>>(),s::<bool>(),s::<Result<ResourceLedger>>(),s::<ResourceLedger>(),s::<&ResourceLedger>(),s::<Result<Ordering>>(),s::<Out>()],s::<Result<Out>>(),true,children)
}
