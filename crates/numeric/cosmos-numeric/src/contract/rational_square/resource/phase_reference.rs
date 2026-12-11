//! 请求标准链和两个内部运行接缝的独立参数/局部/完整返回u128模型。
use core::sync::atomic::{AtomicBool,Ordering};
use cosmos_foundation::{CancellationState,CancellationToken,Result};
use cosmos_memory::{BufferLayout,Building,LoanBuffer,LoanControlCosts};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger};
use crate::{RationalRef,IntegerRef,IntegerSign,NaturalRef,NaturalCapacity,SquareClassification,
    cost::contract::reference::{s,frame}};
use super::reference::initial;
type P3<'a>=(&'a mut[u32],&'a mut[u32],&'a mut[u32]);
pub(super) fn request()->[u128;6] {
    let get=frame(&[s::<usize>()],&[],s::<*mut u8>(),false,&[]);
    let cast=frame(&[s::<*mut u8>()],&[],s::<*mut u8>(),false,&[]);
    let intrinsic=frame(&[s::<*mut u8>(),s::<u8>()],&[],s::<()>(),false,&[]);
    let atomic=frame(&[s::<*mut u8>(),s::<u8>(),s::<Ordering>()],&[],s::<()>(),false,&[intrinsic]);
    let store=frame(&[s::<&AtomicBool>(),s::<bool>(),s::<Ordering>()],&[],s::<()>(),false,&[get,cast,atomic]);
    let request=frame(&[s::<&CancellationState>()],&[],s::<()>(),false,&[store]);
    [get,cast,intrinsic,atomic,store,request]
}
pub(super) fn model(sources:&[u128;12],loan:&LoanControlCosts,split:u128)->[u128;4] {
    let fill=|c:&[u128]|frame(&[s::<&ResourceLedger>(),s::<BufferLayout<u32>>(),s::<&CancellationState>(),s::<CancellationToken<'_>>()],
        &[s::<Result<BudgetedBuffer<'_,u32,Building>>>(),s::<BudgetedBuffer<'_,u32,Building>>(),s::<&mut BudgetedBuffer<'_,u32,Building>>(),
            s::<LoanBuffer<'_,u32>>(),s::<&BufferLayout<u32>>(),3*s::<usize>(),2*s::<bool>(),
            2*s::<&mut LoanBuffer<'_,u32>>(),s::<&LoanBuffer<'_,u32>>(),2*s::<Result<()>>()],
        s::<Result<SquareClassification>>(),true,c);
    let between=|c:&[u128]|frame(&[s::<&ResourceLedger>(),s::<&RationalRef<'_,'_>>(),3*s::<&NaturalCapacity>(),s::<BufferLayout<u32>>(),
            s::<&CancellationState>(),s::<CancellationToken<'_>>()],
        &[initial(),s::<&mut[u32]>(),s::<Result<P3<'_>>>(),s::<P3<'_>>(),3*s::<&mut[u32]>(),3*s::<&[u32]>(),
            2*s::<Result<()>>(),s::<&IntegerRef<'_>>(),s::<IntegerSign>(),2*s::<&NaturalRef<'_>>(),6*s::<&mut[u32]>(),
            2*s::<Result<SquareClassification>>(),s::<SquareClassification>()],s::<Result<SquareClassification>>(),true,c);
    let qfill=fill(&[loan.fill as u128,loan.len as u128,sources[8],sources[11],sources[0]]);
    let qbetween=between(&[sources[4],loan.fill as u128,loan.mut_slice as u128,loan.len as u128,sources[8],split,sources[1],sources[11],sources[0]]);
    [fill(&[]),between(&[]),qfill,qbetween]
}
