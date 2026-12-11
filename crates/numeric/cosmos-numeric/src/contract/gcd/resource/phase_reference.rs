//! 六阶段独立u128模型，保留两完整初始化对象及真实跨段值，不读新增H/Q。
use core::cmp::Ordering;
use cosmos_foundation::{CancellationState,CancellationToken,Result,error_new_control_cost};
use cosmos_memory::{BufferLayout,Building,LoanBuffer,loan_control_costs,buffer_layout_capacity_control_cost};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger};
use crate::{NaturalRef,NaturalCapacity};
use crate::cost::{contract::reference::{s,frame,model as old_model},gcd_contract::reference::model as gcd_model};
use super::reference;
pub(super) fn model()->[u128;8] {
    let old=old_model();let gcd=gcd_model();let ordinary=reference::model();let loan=loan_control_costs::<u32>().unwrap();let error=error_new_control_cost().unwrap() as u128;
    let fill_params=[s::<&ResourceLedger>(),2*s::<BufferLayout<u32>>(),s::<&CancellationState>(),s::<CancellationToken<'_>>()];
    let parameters=[s::<&ResourceLedger>(),2*s::<&NaturalRef<'_>>(),2*s::<&NaturalCapacity>(),2*s::<BufferLayout<u32>>(),s::<&CancellationState>(),s::<CancellationToken<'_>>()];
    let partial=s::<Result<BudgetedBuffer<'_,u32,Building>>>()+s::<BudgetedBuffer<'_,u32,Building>>()+s::<&mut BudgetedBuffer<'_,u32,Building>>()+s::<LoanBuffer<'_,u32>>()+s::<&BufferLayout<u32>>()+3*s::<usize>()+s::<bool>()+2*s::<&mut LoanBuffer<'_,u32>>()+2*s::<&LoanBuffer<'_,u32>>()+s::<Result<()>>();
    let g_filled=s::<Result<BudgetedBuffer<'_,u32,Building>>>()+s::<BudgetedBuffer<'_,u32,Building>>()+s::<&mut BudgetedBuffer<'_,u32,Building>>()+s::<LoanBuffer<'_,u32>>()+s::<&BufferLayout<u32>>()+2*s::<usize>()+s::<&mut LoanBuffer<'_,u32>>()+s::<&LoanBuffer<'_,u32>>()+s::<Result<()>>()+s::<bool>();
    let initialized=2*reference::owner_objects()+4*s::<&mut[u32]>()+s::<Result<(&mut[u32],&mut[u32],&mut[u32])>>()+s::<(&mut[u32],&mut[u32],&mut[u32])>();
    let preflight=4*s::<&[u32]>()+s::<Result<(u64,u64)>>()+s::<(u64,u64)>()+2*s::<u64>();
    let copies=2*s::<&[u32]>()+2*s::<&mut[u32]>()+2*s::<Result<usize>>()+2*s::<usize>();
    let working=3*s::<&mut[u32]>()+s::<Result<NaturalRef<'_>>>()+s::<NaturalRef<'_>>()+s::<&NaturalRef<'_>>()+s::<&[u32]>();
    let fill_children=[loan.fill as u128,loan.len as u128,buffer_layout_capacity_control_cost::<u32>().unwrap() as u128,error];
    let children=[gcd.all,old.all,loan.fill as u128,loan.len as u128,loan.mut_slice as u128,buffer_layout_capacity_control_cost::<u32>().unwrap() as u128,ordinary[1],error];
    let fill_g=frame(&fill_params,&[partial],s::<Result<Ordering>>(),true,&fill_children);
    let fill_scratch=frame(&fill_params,&[g_filled,partial],s::<Result<Ordering>>(),true,&fill_children);
    let initial_copy=frame(&parameters,&[initialized,preflight,s::<&[u32]>(),s::<&mut[u32]>(),s::<usize>(),s::<&mut usize>(),s::<Result<bool>>(),s::<bool>()],s::<Result<Ordering>>(),true,&children);
    let rotation=frame(&parameters,&[initialized,preflight,copies,8*s::<&mut[u32]>(),2*s::<&[u32]>(),3*s::<Result<NaturalRef<'_>>>(),2*s::<NaturalRef<'_>>(),2*s::<&NaturalRef<'_>>(),2*s::<Result<usize>>(),s::<usize>()],s::<Result<Ordering>>(),true,&children);
    let final_copy=frame(&parameters,&[initialized,preflight,copies,working,s::<&mut[u32]>(),s::<usize>(),s::<&mut usize>(),s::<Result<bool>>(),s::<bool>()],s::<Result<Ordering>>(),true,&children);
    let finish=frame(&parameters,&[initialized,preflight,copies,working,s::<&mut[u32]>(),s::<Result<usize>>(),s::<usize>(),s::<&[u32]>(),s::<Result<NaturalRef<'_>>>()],s::<Result<Ordering>>(),true,&children);
    let peak=fill_g.max(fill_scratch).max(initial_copy).max(rotation).max(final_copy).max(finish);
    [fill_g,fill_scratch,initial_copy,rotation,final_copy,finish,reference::round_model(false,&[]),reference::round_model(false,&reference::outer_children(peak))]
}
