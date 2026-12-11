//! 普通双owner独立u128模型，分别重建参数/局部/完整返回，不调用新增报价。
use core::cmp::Ordering;
use cosmos_foundation::{CancellationState,CancellationToken,Result,error_new_control_cost,checked_usize_to_u64_control_cost,checked_u64_binary_control_cost};
use cosmos_memory::{BufferLayout,Building,LoanBuffer,loan_control_costs,buffer_layout_allocation_bytes_control_cost,buffer_layout_for_capacity_control_cost,buffer_layout_capacity_control_cost,two_buffer_query_control_cost};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger,LedgerSnapshot,two_buffer_control_cost,resource_entry_control_cost};
use crate::{NaturalRef,NaturalCapacity};
use crate::cost::{contract::reference::{s,frame,model as old_model},gcd_contract::reference::model as gcd_model};
use super::host::Out;
pub(super) fn completion()->[u128;2] {
    let old=old_model();
    let token=frame(&[s::<&CancellationState>()],&[s::<Option<&CancellationState>>()],s::<CancellationToken<'_>>(),false,&[]);
    let decide=frame(&[s::<Result<Ordering>>(),s::<CancellationToken<'_>>()],&[s::<Ordering>(),s::<Result<()>>()],s::<Result<Ordering>>(),true,&[old.observe]);
    let finished=frame(&[s::<&ResourceLedger>(),s::<Result<Ordering>>(),s::<CancellationToken<'_>>()],&[s::<Result<()>>(),s::<LedgerSnapshot>(),s::<Result<Ordering>>()],s::<Out>(),true,&[decide]); [token,finished]
}
pub(super) fn owner_objects()->u128 {
    s::<Result<BudgetedBuffer<'_,u32,Building>>>()+s::<BudgetedBuffer<'_,u32,Building>>()+s::<&mut BudgetedBuffer<'_,u32,Building>>()+s::<LoanBuffer<'_,u32>>()+s::<&BufferLayout<u32>>()+2*s::<usize>()+2*s::<&mut LoanBuffer<'_,u32>>()+s::<&LoanBuffer<'_,u32>>()+s::<Result<()>>()+s::<bool>()+s::<&mut[u32]>()
}
pub(super) fn round_model(ordinary:bool,children:&[u128])->u128 {
    let ranges=if ordinary {3}else{2};let locals64=if ordinary {24}else{22};let locals_usize=if ordinary {6}else{5};
    frame(&[ranges*s::<&[u32]>(),s::<&CancellationState>(),s::<u64>()],&[s::<CancellationToken<'_>>(),s::<Result<()>>(),locals_usize*s::<usize>(),s::<Option<u64>>(),locals64*s::<u64>(),ranges*s::<Result<NaturalRef<'_>>>(),ranges*s::<NaturalRef<'_>>(),ranges*s::<&NaturalRef<'_>>(),s::<Result<(NaturalCapacity,NaturalCapacity)>>(),s::<(NaturalCapacity,NaturalCapacity)>(),2*s::<NaturalCapacity>(),2*s::<&NaturalCapacity>(),s::<Result<BufferLayout<u32>>>(),2*s::<BufferLayout<u32>>(),2*s::<&BufferLayout<u32>>(),s::<Result<u64>>(),s::<bool>(),s::<Result<ResourceLedger>>(),s::<ResourceLedger>(),s::<&ResourceLedger>(),s::<Result<Ordering>>(),s::<Out>()],s::<Result<Out>>(),true,children)
}
pub(super) fn outer_children(business:u128)->[u128;14] {
    let old=old_model();let gcd=gcd_model();let completion=completion();
    [completion[0],old.observe,old.standard[2],s::<usize>(),checked_usize_to_u64_control_cost().unwrap() as u128,checked_u64_binary_control_cost().unwrap() as u128,gcd.all,old.all,buffer_layout_for_capacity_control_cost::<u32>().unwrap() as u128,buffer_layout_allocation_bytes_control_cost::<u32>().unwrap() as u128,two_buffer_query_control_cost().unwrap() as u128,business,completion[1],error_new_control_cost().unwrap() as u128]
}
pub(super) fn runtime2()->u128 {
    let m=two_buffer_control_cost::<u32>().unwrap();let k=resource_entry_control_cost::<u32>().unwrap();
    let m2=u128::from(m)+s::<LoanBuffer<'_,u32>>();assert!(m2<=u128::from(u64::MAX));m2.max(u128::from(k))
}
pub(super) fn model()->[u128;6] {
    let old=old_model();let gcd=gcd_model();let loan=loan_control_costs::<u32>().unwrap();let error=error_new_control_cost().unwrap() as u128;
    let std_split=frame(&[s::<&mut[u32]>(),s::<usize>()],&[],s::<Option<(&mut[u32],&mut[u32])>>(),false,&[]);
    let split=frame(&[s::<&mut[u32]>(),s::<&NaturalCapacity>()],&[4*s::<usize>(),3*s::<bool>(),6*s::<&mut[u32]>(),2*s::<Option<(&mut[u32],&mut[u32])>>(),2*s::<(&mut[u32],&mut[u32])>(),s::<(&mut[u32],&mut[u32],&mut[u32])>()],s::<Result<(&mut[u32],&mut[u32],&mut[u32])>>(),true,&[old.all,old.standard[2],std_split,error]);
    let scratch=frame(&[s::<&ResourceLedger>(),2*s::<&NaturalRef<'_>>(),s::<&mut[u32]>(),2*s::<&NaturalCapacity>(),s::<BufferLayout<u32>>(),s::<CancellationToken<'_>>()],&[owner_objects(),7*s::<&mut[u32]>(),s::<Result<(&mut[u32],&mut[u32],&mut[u32])>>(),s::<(&mut[u32],&mut[u32],&mut[u32])>(),s::<Result<NaturalRef<'_>>>()],s::<Result<NaturalRef<'_>>>(),true,&[gcd.all,loan.fill as u128,loan.mut_slice as u128,loan.len as u128,buffer_layout_capacity_control_cost::<u32>().unwrap() as u128,split,error]);
    let run=frame(&[s::<&ResourceLedger>(),3*s::<&NaturalRef<'_>>(),2*s::<&NaturalCapacity>(),2*s::<BufferLayout<u32>>(),s::<CancellationToken<'_>>()],&[owner_objects(),s::<&mut[u32]>(),s::<Result<NaturalRef<'_>>>(),s::<NaturalRef<'_>>(),s::<&NaturalRef<'_>>(),s::<LedgerSnapshot>(),2*s::<u64>(),s::<Option<u64>>(),3*s::<bool>(),s::<Result<Ordering>>()],s::<Result<Ordering>>(),true,&[scratch,old.all,loan.fill as u128,loan.mut_slice as u128,loan.len as u128,buffer_layout_capacity_control_cost::<u32>().unwrap() as u128,buffer_layout_allocation_bytes_control_cost::<u32>().unwrap() as u128,checked_u64_binary_control_cost().unwrap() as u128,error]);
    [std_split,split,scratch,run,round_model(true,&[]),round_model(true,&outer_children(run))]
}
