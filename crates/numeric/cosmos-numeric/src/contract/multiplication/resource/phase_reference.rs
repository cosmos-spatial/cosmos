//! 阶段宿主独立u128参考；不调用新生产报价，不省跨段保留对象。
use core::cmp::Ordering;
use cosmos_foundation::{CancellationState,CancellationToken,Result,error_new_control_cost,checked_usize_to_u64_control_cost,checked_u64_binary_control_cost};
use cosmos_memory::{BufferLayout,Building,LoanBuffer,loan_control_costs,buffer_layout_allocation_bytes_control_cost,two_buffer_query_control_cost};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger,LedgerSnapshot};
use crate::{NaturalRef,NaturalCapacity};
use crate::cost::{contract::reference::{s,frame,model as old_model},multiplication_contract::reference::model as mul_model};
use super::host::Out;
fn round_model(children:&[u128])->u128 {
    frame(&[2*s::<&[u32]>(),s::<&CancellationState>(),s::<u64>()],
        &[s::<CancellationToken<'_>>(),s::<Result<()>>(),4*s::<usize>(),s::<Option<u64>>(),16*s::<u64>(),
            2*s::<Result<NaturalRef<'_>>>(),2*s::<NaturalRef<'_>>(),2*s::<&NaturalRef<'_>>(),s::<Result<NaturalCapacity>>(),s::<NaturalCapacity>(),s::<&NaturalCapacity>(),
            s::<BufferLayout<u32>>(),s::<&BufferLayout<u32>>(),s::<Result<u64>>(),s::<bool>(),s::<Result<ResourceLedger>>(),s::<ResourceLedger>(),s::<&ResourceLedger>(),s::<Result<Ordering>>(),s::<Out>()],
        s::<Result<Out>>(),true,children)
}

pub(super) fn model()->[u128;6] {
    let old=old_model();let mul=mul_model();let loan=loan_control_costs::<u32>().unwrap();let error=error_new_control_cost().unwrap() as u128;
    let fill=frame(&[s::<&ResourceLedger>(),s::<&NaturalCapacity>(),s::<BufferLayout<u32>>(),s::<&CancellationState>(),s::<CancellationToken<'_>>()],
        &[s::<Result<BudgetedBuffer<'_,u32,Building>>>(),s::<BudgetedBuffer<'_,u32,Building>>(),s::<&mut BudgetedBuffer<'_,u32,Building>>(),s::<LoanBuffer<'_,u32>>(),2*s::<&mut LoanBuffer<'_,u32>>(),2*s::<&LoanBuffer<'_,u32>>(),3*s::<usize>(),s::<Result<()>>()],
        s::<Result<Ordering>>(),true,&[old.all,loan.fill as u128,loan.len as u128,error]);
    let clear=frame(&[s::<&ResourceLedger>(),2*s::<&NaturalRef<'_>>(),s::<&NaturalCapacity>(),s::<BufferLayout<u32>>(),s::<&CancellationState>(),s::<CancellationToken<'_>>()],
        &[s::<Result<BudgetedBuffer<'_,u32,Building>>>(),s::<BudgetedBuffer<'_,u32,Building>>(),s::<&mut BudgetedBuffer<'_,u32,Building>>(),s::<LoanBuffer<'_,u32>>(),2*s::<&mut LoanBuffer<'_,u32>>(),s::<&LoanBuffer<'_,u32>>(),5*s::<usize>(),s::<u64>(),2*s::<bool>(),s::<Result<()>>(),2*s::<&mut[u32]>(),s::<&[u32]>(),s::<Result<(u64,usize,usize)>>(),s::<(u64,usize,usize)>(),s::<&mut usize>(),s::<Result<bool>>()],
        s::<Result<Ordering>>(),true,&[mul.all,old.all,loan.fill as u128,loan.mut_slice as u128,loan.len as u128,error]);
    let step=frame(&[s::<&ResourceLedger>(),2*s::<&NaturalRef<'_>>(),s::<&NaturalCapacity>(),s::<BufferLayout<u32>>(),s::<&CancellationState>(),s::<CancellationToken<'_>>()],
        &[s::<Result<BudgetedBuffer<'_,u32,Building>>>(),s::<BudgetedBuffer<'_,u32,Building>>(),s::<&mut BudgetedBuffer<'_,u32,Building>>(),s::<LoanBuffer<'_,u32>>(),2*s::<&mut LoanBuffer<'_,u32>>(),s::<&LoanBuffer<'_,u32>>(),8*s::<usize>(),2*s::<u64>(),3*s::<bool>(),s::<Result<()>>(),3*s::<&mut[u32]>(),3*s::<&[u32]>(),s::<Result<(u64,usize,usize)>>(),s::<(u64,usize,usize)>(),3*s::<&mut usize>(),s::<&mut u64>(),2*s::<Result<bool>>()],
        s::<Result<Ordering>>(),true,&[mul.all,old.all,loan.fill as u128,loan.mut_slice as u128,loan.len as u128,error]);
    // 这是同一finish父参数/局部清单的代数增量；不调用阶段step业务。
    let phase_finish=step+5*s::<bool>()+s::<&mut[u32]>()+s::<Result<NaturalRef<'_>>>();
    let decide=frame(&[s::<Result<Ordering>>(),s::<CancellationToken<'_>>()],&[s::<Ordering>(),s::<Result<()>>()],s::<Result<Ordering>>(),true,&[old.observe]);
    let finish=frame(&[s::<&ResourceLedger>(),s::<Result<Ordering>>(),s::<CancellationToken<'_>>()],
        &[s::<Result<()>>(),s::<LedgerSnapshot>(),s::<Result<Ordering>>()],s::<Out>(),true,&[decide]);
    let make_token=frame(&[s::<&CancellationState>()],&[s::<Option<&CancellationState>>()],s::<CancellationToken<'_>>(),false,&[]);
    let total=round_model(&[make_token,old.observe,old.standard[2],s::<usize>(),checked_usize_to_u64_control_cost().unwrap() as u128,
        checked_u64_binary_control_cost().unwrap() as u128,mul.all,old.all,buffer_layout_allocation_bytes_control_cost::<u32>().unwrap() as u128,
        two_buffer_query_control_cost().unwrap() as u128,fill.max(clear).max(step).max(phase_finish),finish,error]);
    [fill,clear,step,phase_finish,round_model(&[]),total]
}
