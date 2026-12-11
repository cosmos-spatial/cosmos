//! 独立重建七阶段参数/局部/跨段槽，旧叶与独立标准二分来源复用。
use core::{cmp::Ordering,ops::RangeTo};
use cosmos_foundation::{CancellationState,CancellationToken,Result,error_new_control_cost,checked_usize_to_u64_control_cost,checked_u64_binary_control_cost};
use cosmos_memory::{BufferLayout,Building,LoanBuffer,loan_control_costs,buffer_layout_allocation_bytes_control_cost,buffer_layout_for_capacity_control_cost,buffer_layout_capacity_control_cost,two_buffer_query_control_cost};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger};
use crate::{NaturalRef,NaturalCapacity};
use crate::cost::{contract::reference::{s,frame,model as old_model},division_contract::reference::model as div_model};
use super::{host::Out,reference};

pub(super) fn model()->[u128;9] {
    let old=old_model(); let division=div_model(); let ordinary=reference::model(); let completion=reference::completion(); let loan=loan_control_costs::<u32>().unwrap(); let error=error_new_control_cost().unwrap() as u128;
    // 以下分别是实际公共参数、完整初始化对象、预检、seed和扩展位轮，未减去旧阶段槽。
    let parameters=[s::<&ResourceLedger>(),2*s::<&NaturalRef<'_>>(),2*s::<&NaturalCapacity>(),s::<BufferLayout<u32>>(),s::<&CancellationState>(),s::<CancellationToken<'_>>()];
    let initialized=s::<Result<BudgetedBuffer<'_,u32,Building>>>()+s::<BudgetedBuffer<'_,u32,Building>>()+s::<&mut BudgetedBuffer<'_,u32,Building>>()+s::<LoanBuffer<'_,u32>>()+s::<&BufferLayout<u32>>()+2*s::<usize>()+2*s::<&mut LoanBuffer<'_,u32>>()+s::<&LoanBuffer<'_,u32>>()+s::<Result<()>>()+s::<bool>()+4*s::<&mut[u32]>()+s::<Result<(&mut[u32],&mut[u32])>>()+s::<(&mut[u32],&mut[u32])>();
    let preflight=2*s::<&[u32]>()+s::<Result<(u64,u64,usize,usize)>>()+s::<(u64,u64,usize,usize)>()+2*s::<u64>()+2*s::<usize>();
    let seed=s::<Option<&mut[u32]>>()+s::<&mut[u32]>()+s::<Result<(usize,usize)>>()+s::<(usize,usize)>()+2*s::<usize>();
    let extension=s::<usize>()+s::<u64>()+s::<&mut[u32]>()+2*s::<&mut usize>()+s::<&mut u64>()+s::<Result<bool>>()+2*s::<bool>();
    let children=[division.all,old.all,loan.fill as u128,loan.mut_slice as u128,loan.len as u128,buffer_layout_capacity_control_cost::<u32>().unwrap() as u128,ordinary[1],error];
    let fill=frame(&[s::<&ResourceLedger>(),s::<BufferLayout<u32>>(),s::<&CancellationState>(),s::<CancellationToken<'_>>()],&[s::<Result<BudgetedBuffer<'_,u32,Building>>>(),s::<BudgetedBuffer<'_,u32,Building>>(),s::<&mut BudgetedBuffer<'_,u32,Building>>(),s::<LoanBuffer<'_,u32>>(),s::<&BufferLayout<u32>>(),3*s::<usize>(),s::<bool>(),2*s::<&mut LoanBuffer<'_,u32>>(),2*s::<&LoanBuffer<'_,u32>>(),s::<Result<()>>()],s::<Result<Ordering>>(),true,&[buffer_layout_capacity_control_cost::<u32>().unwrap() as u128,loan.fill as u128,loan.len as u128,error]);
    let clear=frame(&parameters,&[initialized,preflight,2*s::<&mut[u32]>(),s::<Result<()>>(),s::<usize>(),s::<&mut usize>(),s::<Result<bool>>(),s::<bool>()],s::<Result<Ordering>>(),true,&children);
    let shift=frame(&parameters,&[initialized,preflight,3*s::<&mut[u32]>(),2*s::<Result<()>>(),2*s::<usize>(),s::<u64>(),2*s::<&mut usize>(),s::<&mut u64>(),s::<Result<bool>>(),s::<bool>()],s::<Result<Ordering>>(),true,&children);
    let compare=frame(&parameters,&[initialized,preflight,seed,extension,3*s::<&[u32]>(),s::<RangeTo<usize>>(),s::<Option<&[u32]>>(),s::<usize>(),s::<&mut usize>(),s::<Result<Option<Ordering>>>(),s::<Option<Ordering>>()],s::<Result<Ordering>>(),true,&children);
    let sub=frame(&parameters,&[initialized,preflight,seed,extension,2*s::<&[u32]>(),s::<Result<Ordering>>(),s::<Ordering>(),2*s::<bool>(),s::<usize>(),s::<u64>(),s::<&mut[u32]>(),2*s::<&mut usize>(),s::<&mut u64>(),s::<Result<bool>>()],s::<Result<Ordering>>(),true,&children);
    let commit=frame(&parameters,&[initialized,preflight,3*s::<&mut[u32]>(),3*s::<Result<()>>(),3*s::<usize>(),s::<u64>(),s::<u32>(),s::<&mut usize>(),s::<Result<bool>>(),s::<bool>()],s::<Result<Ordering>>(),true,&children);
    let finish=frame(&parameters,&[initialized,preflight,4*s::<&mut[u32]>(),s::<Option<&mut[u32]>>(),s::<Result<(usize,usize)>>(),s::<(usize,usize)>(),2*s::<usize>(),2*s::<Result<NaturalRef<'_>>>(),s::<NaturalRef<'_>>()],s::<Result<Ordering>>(),true,&children);
    let business=fill.max(clear).max(shift).max(compare).max(sub).max(commit).max(finish);
    let total=round_model(&[completion[0],old.observe,old.standard[2],s::<usize>(),checked_usize_to_u64_control_cost().unwrap() as u128,checked_u64_binary_control_cost().unwrap() as u128,division.all,old.all,buffer_layout_for_capacity_control_cost::<u32>().unwrap() as u128,buffer_layout_allocation_bytes_control_cost::<u32>().unwrap() as u128,two_buffer_query_control_cost().unwrap() as u128,business,completion[1],error]);
    [fill,clear,shift,compare,sub,commit,finish,round_model(&[]),total]
}
fn round_model(children:&[u128])->u128 {
    frame(&[2*s::<&[u32]>(),s::<&CancellationState>(),s::<u64>()],&[s::<CancellationToken<'_>>(),s::<Result<()>>(),6*s::<usize>(),s::<Option<u64>>(),19*s::<u64>(),2*s::<Result<NaturalRef<'_>>>(),2*s::<NaturalRef<'_>>(),2*s::<&NaturalRef<'_>>(),s::<Result<(NaturalCapacity,NaturalCapacity)>>(),s::<(NaturalCapacity,NaturalCapacity)>(),2*s::<NaturalCapacity>(),2*s::<&NaturalCapacity>(),s::<Result<BufferLayout<u32>>>(),s::<BufferLayout<u32>>(),s::<&BufferLayout<u32>>(),s::<Result<u64>>(),s::<bool>(),s::<Result<ResourceLedger>>(),s::<ResourceLedger>(),s::<&ResourceLedger>(),s::<Result<Ordering>>(),s::<Out>()],s::<Result<Out>>(),true,children)
}
