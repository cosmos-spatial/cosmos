//! 独立u128按参数、局部和完整返回重建宿主；不读取新宿主Q作期望。
use cosmos_foundation::{CancellationState,CancellationToken,Result,error_new_control_cost,checked_usize_to_u64_control_cost,checked_u64_binary_control_cost};
use cosmos_memory::{BufferLayout,Building,LoanBuffer,loan_control_costs,buffer_layout_for_capacity_control_cost,
    buffer_layout_capacity_control_cost,buffer_layout_allocation_bytes_control_cost,two_buffer_query_control_cost};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger,LedgerSnapshot};
use crate::{RationalRef,NaturalCapacity,SquareClassification,cost::{contract::reference::{s,frame,model as old_model},
    rational_square_contract::reference::model as square_model}};
use super::{host::Out,phase_reference};
type P2<'a>=(&'a mut[u32],&'a mut[u32]);
type P3<'a>=(&'a mut[u32],&'a mut[u32],&'a mut[u32]);
type CCC=(NaturalCapacity,NaturalCapacity,NaturalCapacity);
pub(super) struct Reference {
    pub(super) held:[u128;5],pub(super) parents:[u128;4],pub(super) sources:[u128;12],
    pub(super) loan:[u64;7],pub(super) all:u128,
}
pub(super) fn initial()->u128 {
    [s::<Result<BudgetedBuffer<'_,u32,Building>>>(),s::<BudgetedBuffer<'_,u32,Building>>(),
        s::<&mut BudgetedBuffer<'_,u32,Building>>(),s::<LoanBuffer<'_,u32>>(),s::<&BufferLayout<u32>>(),
        s::<usize>(),s::<&mut LoanBuffer<'_,u32>>(),s::<Result<()>>(),s::<&LoanBuffer<'_,u32>>(),
        s::<usize>(),s::<bool>(),s::<&mut LoanBuffer<'_,u32>>(),s::<&mut[u32]>()]
        .into_iter().try_fold(0,u128::checked_add).unwrap()
}
pub(super) fn round(c:&[u128])->u128 {
    frame(&[s::<&RationalRef<'_,'_>>(),2*s::<usize>(),s::<&CancellationState>(),s::<u64>()],
        &[23*s::<u64>(),s::<CancellationToken<'_>>(),s::<Result<()>>(),6*s::<usize>(),s::<Option<u64>>(),
            s::<Result<CCC>>(),s::<CCC>(),3*s::<NaturalCapacity>(),3*s::<&NaturalCapacity>(),
            s::<Result<BufferLayout<u32>>>(),s::<BufferLayout<u32>>(),s::<&BufferLayout<u32>>(),s::<Result<u64>>(),
            s::<bool>(),s::<Result<ResourceLedger>>(),s::<ResourceLedger>(),s::<&ResourceLedger>(),
            s::<Result<SquareClassification>>(),s::<Out>()],s::<Result<Out>>(),true,c)
}
pub(super) fn model()->Reference {
    let old=old_model();let square=square_model();let loan=loan_control_costs::<u32>().unwrap();
    let sources=[error_new_control_cost().unwrap() as u128,old.observe,old.standard[2],old.all,square.all,
        checked_usize_to_u64_control_cost().unwrap() as u128,checked_u64_binary_control_cost().unwrap() as u128,
        buffer_layout_for_capacity_control_cost::<u32>().unwrap() as u128,buffer_layout_capacity_control_cost::<u32>().unwrap() as u128,
        buffer_layout_allocation_bytes_control_cost::<u32>().unwrap() as u128,two_buffer_query_control_cost().unwrap() as u128,phase_reference::request()[5]];
    let std_split=frame(&[s::<&mut[u32]>(),s::<usize>()],&[],s::<Option<P2<'_>>>(),false,&[]);
    let split=|c:&[u128]|frame(&[s::<&mut[u32]>(),3*s::<&NaturalCapacity>()],
        &[6*s::<usize>(),3*s::<bool>(),2*s::<&mut[u32]>(),2*s::<Option<P2<'_>>>(),2*s::<P2<'_>>(),
            4*s::<&mut[u32]>(),s::<P3<'_>>()],s::<Result<P3<'_>>>(),true,c);
    let split_q=split(&[old.all,old.standard[2],std_split,sources[0]]);
    let run=|c:&[u128]|frame(&[s::<&ResourceLedger>(),s::<&RationalRef<'_,'_>>(),3*s::<&NaturalCapacity>(),s::<BufferLayout<u32>>(),s::<CancellationToken<'_>>()],
        &[initial(),s::<&mut[u32]>(),s::<Result<P3<'_>>>(),s::<P3<'_>>(),3*s::<&mut[u32]>(),3*s::<&mut[u32]>(),s::<Result<SquareClassification>>()],
        s::<Result<SquareClassification>>(),true,c);
    let run_q=run(&[square.all,loan.fill as u128,loan.mut_slice as u128,loan.len as u128,sources[8],split_q,sources[0]]);
    let finish=|c:&[u128]|frame(&[s::<&ResourceLedger>(),s::<Result<SquareClassification>>(),s::<CancellationToken<'_>>()],
        &[s::<Result<()>>(),s::<LedgerSnapshot>(),s::<SquareClassification>(),s::<Result<()>>(),s::<Result<SquareClassification>>()],
        s::<Out>(),true,c);
    let finish_q=finish(&[old.observe]);
    let token=frame(&[s::<&CancellationState>()],&[s::<Option<&CancellationState>>()],s::<CancellationToken<'_>>(),false,&[]);
    let common=[token,old.observe,s::<usize>(),sources[5],sources[6],square.all,old.all,sources[7],sources[9],sources[10]];
    let normal=round(&common.into_iter().chain([run_q,finish_q,sources[0]]).collect::<std::vec::Vec<_>>());
    let phases=phase_reference::model(&sources,&loan,split_q);
    let fill=round(&common.into_iter().chain([phases[2],finish_q,sources[0]]).collect::<std::vec::Vec<_>>());
    let between=round(&common.into_iter().chain([phases[3],finish_q,sources[0]]).collect::<std::vec::Vec<_>>());
    let late=round(&common.into_iter().chain([run_q,finish_q,sources[0],sources[11]]).collect::<std::vec::Vec<_>>());
    let parents=[normal,fill,between,late];let all=parents.into_iter().max().unwrap();
    Reference {held:[std_split,split(&[]),run(&[]),finish(&[]),round(&[])],parents,sources,
        loan:[loan.len,loan.capacity,loan.slice,loan.append,loan.truncate,loan.mut_slice,loan.fill],all}
}
