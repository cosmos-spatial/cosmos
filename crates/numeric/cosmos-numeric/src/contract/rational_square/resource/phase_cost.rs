//! 三接缝完整H及真实Relaxed取消请求标准链，不复制Base实现。
use core::sync::atomic::{AtomicBool,Ordering};
use cosmos_foundation::{CancellationState,CancellationToken,Error,Result};
use cosmos_memory::{BufferLayout,Building,LoanBuffer};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger};
use crate::{RationalRef,IntegerRef,IntegerSign,NaturalRef,NaturalCapacity,SquareClassification,cost::arithmetic::{frame,size}};
use super::cost;
type P3<'a>=(&'a mut[u32],&'a mut[u32],&'a mut[u32]);
/// Sized Storage指针按Rust Reference取真实指针尺寸；对象链逐项保留，非机器栈。
pub(super) const fn request_parents()->[Option<u64>;6] {
    let get=frame(&[(1,size::<usize>()),(1,size::<*mut u8>())],&[]);
    let cast=frame(&[(2,size::<*mut u8>())],&[]);
    let intrinsic=frame(&[(1,size::<*mut u8>()),(1,size::<u8>()),(1,size::<()>())],&[]);
    let atomic=frame(&[(1,size::<*mut u8>()),(1,size::<u8>()),(1,size::<Ordering>()),(1,size::<()>())],&[intrinsic]);
    let store=frame(&[(1,size::<&AtomicBool>()),(1,size::<bool>()),(1,size::<Ordering>()),(1,size::<()>())],&[get,cast,atomic]);
    let request=frame(&[(1,size::<&CancellationState>()),(1,size::<()>())],&[store]);
    [get,cast,intrinsic,atomic,store,request]
}
pub(super) const fn request()->Option<u64> {request_parents()[5]}
pub(super) const fn fill(c:&[Option<u64>])->Option<u64> {
    frame(&[(1,size::<&ResourceLedger>()),(1,size::<BufferLayout<u32>>()),(1,size::<&CancellationState>()),(1,size::<CancellationToken<'_>>()),
        (1,size::<Result<BudgetedBuffer<'_,u32,Building>>>()),(1,size::<BudgetedBuffer<'_,u32,Building>>()),(1,size::<&mut BudgetedBuffer<'_,u32,Building>>()),
        (1,size::<LoanBuffer<'_,u32>>()),(1,size::<&BufferLayout<u32>>()),(3,size::<usize>()),(2,size::<bool>()),
        (2,size::<&mut LoanBuffer<'_,u32>>()),(1,size::<&LoanBuffer<'_,u32>>()),(2,size::<Result<()>>()),
        (1,size::<Result<SquareClassification>>()),(1,size::<Error>())],c)
}
pub(super) const fn between(c:&[Option<u64>])->Option<u64> {
    frame(&[(1,size::<&ResourceLedger>()),(1,size::<&RationalRef<'_,'_>>()),(3,size::<&NaturalCapacity>()),(1,size::<BufferLayout<u32>>()),
        (1,size::<&CancellationState>()),(1,size::<CancellationToken<'_>>()),(1,cost::initial()),(10,size::<&mut[u32]>()),
        (1,size::<Result<P3<'_>>>()),(1,size::<P3<'_>>()),(3,size::<&[u32]>()),(2,size::<Result<()>>()),
        (1,size::<&IntegerRef<'_>>()),(1,size::<IntegerSign>()),(2,size::<&NaturalRef<'_>>()),
        (3,size::<Result<SquareClassification>>()),(1,size::<SquareClassification>()),(1,size::<Error>())],c)
}
