//! 单owner三槽家族完整H/Q；十三来源和完整Loan先整体已知。
use cosmos_foundation::{CancellationState,CancellationToken,Error,Result,error_new_control_cost,cancellation_token_control_cost,
    checked_usize_to_u64_control_cost,checked_u64_binary_control_cost};
use cosmos_memory::{BufferLayout,Building,LoanBuffer,LoanControlCosts,loan_control_costs,buffer_layout_for_capacity_control_cost,
    buffer_layout_capacity_control_cost,buffer_layout_allocation_bytes_control_cost,two_buffer_query_control_cost};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger,LedgerSnapshot};
use crate::{NaturalCapacity,RationalRef,SquareClassification,natural_representation_control_cost,rational_square_control_cost};
use crate::cost::{arithmetic::{frame,size},common,standard};
use crate::contract::resource::cost::make_token;
use super::{host::Out,phase_cost};
type P2<'a>=(&'a mut[u32],&'a mut[u32]);
type P3<'a>=(&'a mut[u32],&'a mut[u32],&'a mut[u32]);
type CCC=(NaturalCapacity,NaturalCapacity,NaturalCapacity);
pub(super) struct Inputs {
    pub(super) error:Option<u64>,pub(super) observe:Option<u64>,pub(super) len:Option<u64>,pub(super) numeric:Option<u64>,
    pub(super) square:Option<u64>,pub(super) loan:Option<LoanControlCosts>,pub(super) to_u64:Option<u64>,pub(super) binary:Option<u64>,
    pub(super) layout_new:Option<u64>,pub(super) layout_cap:Option<u64>,pub(super) layout_bytes:Option<u64>,
    pub(super) query03b:Option<u64>,pub(super) request:Option<u64>,
}
pub(super) const fn inputs()->Inputs {
    Inputs {error:error_new_control_cost(),observe:common::observe(cancellation_token_control_cost(),error_new_control_cost()),
        len:standard::len_cost(),numeric:natural_representation_control_cost(),square:rational_square_control_cost(),
        loan:loan_control_costs::<u32>(),to_u64:checked_usize_to_u64_control_cost(),binary:checked_u64_binary_control_cost(),
        layout_new:buffer_layout_for_capacity_control_cost::<u32>(),layout_cap:buffer_layout_capacity_control_cost::<u32>(),
        layout_bytes:buffer_layout_allocation_bytes_control_cost::<u32>(),query03b:two_buffer_query_control_cost(),request:phase_cost::request()}
}
pub(super) const fn std_split(c:&[Option<u64>])->Option<u64> {
    frame(&[(1,size::<&mut[u32]>()),(1,size::<usize>()),(1,size::<Option<P2<'_>>>() )],c)
}
pub(super) const fn split(c:&[Option<u64>])->Option<u64> {
    frame(&[(7,size::<&mut[u32]>()),(3,size::<&NaturalCapacity>()),(6,size::<usize>()),(3,size::<bool>()),
        (2,size::<Option<P2<'_>>>()),(2,size::<P2<'_>>()),(1,size::<P3<'_>>()),(1,size::<Result<P3<'_>>>()),(1,size::<Error>())],c)
}
pub(super) const fn initial()->Option<u64> {
    frame(&[(1,size::<Result<BudgetedBuffer<'_,u32,Building>>>()),(1,size::<BudgetedBuffer<'_,u32,Building>>()),
        (1,size::<&mut BudgetedBuffer<'_,u32,Building>>()),(1,size::<LoanBuffer<'_,u32>>()),(1,size::<&BufferLayout<u32>>()),
        (2,size::<usize>()),(2,size::<&mut LoanBuffer<'_,u32>>()),(1,size::<&LoanBuffer<'_,u32>>()),
        (1,size::<Result<()>>()),(1,size::<bool>()),(1,size::<&mut[u32]>())],&[])
}
pub(super) const fn run(c:&[Option<u64>])->Option<u64> {
    frame(&[(1,size::<&ResourceLedger>()),(1,size::<&RationalRef<'_,'_>>()),(3,size::<&NaturalCapacity>()),
        (1,size::<BufferLayout<u32>>()),(1,size::<CancellationToken<'_>>()),(1,initial()),
        (7,size::<&mut[u32]>()),(1,size::<Result<P3<'_>>>()),(1,size::<P3<'_>>()),
        (2,size::<Result<SquareClassification>>()),(1,size::<Error>())],c)
}
pub(super) const fn finish(c:&[Option<u64>])->Option<u64> {
    frame(&[(1,size::<&ResourceLedger>()),(2,size::<Result<SquareClassification>>()),(1,size::<CancellationToken<'_>>()),
        (2,size::<Result<()>>()),(1,size::<LedgerSnapshot>()),(1,size::<SquareClassification>()),(1,size::<Out>()),(1,size::<Error>())],c)
}
pub(super) const fn round(c:&[Option<u64>])->Option<u64> {
    frame(&[(1,size::<&RationalRef<'_,'_>>()),(1,size::<&CancellationState>()),(24,size::<u64>()),(1,size::<CancellationToken<'_>>()),
        (1,size::<Result<()>>()),(8,size::<usize>()),(1,size::<Option<u64>>()),(1,size::<Result<CCC>>()),(1,size::<CCC>()),
        (3,size::<NaturalCapacity>()),(3,size::<&NaturalCapacity>()),(1,size::<Result<BufferLayout<u32>>>()),
        (1,size::<BufferLayout<u32>>()),(1,size::<&BufferLayout<u32>>()),(1,size::<Result<u64>>()),(1,size::<bool>()),
        (1,size::<Result<ResourceLedger>>()),(1,size::<ResourceLedger>()),(1,size::<&ResourceLedger>()),
        (1,size::<Result<SquareClassification>>()),(1,size::<Out>()),(1,size::<Result<Out>>()),(1,size::<Error>())],c)
}
pub(super) const fn split_cost(l:&Inputs)->Option<u64> {split(&[l.numeric,l.len,std_split(&[]),l.error])}
pub(super) const fn parents(l:&Inputs)->[Option<u64>;4] {
    let loan=match &l.loan {Some(loan)=>loan,None=>return [None;4]};
    let business=run(&[l.square,Some(loan.fill),Some(loan.mut_slice),Some(loan.len),l.layout_cap,split_cost(l),l.error]);
    let filled=phase_cost::fill(&[Some(loan.fill),Some(loan.len),l.layout_cap,l.request,l.error]);
    let between=phase_cost::between(&[l.square,Some(loan.fill),Some(loan.mut_slice),Some(loan.len),l.layout_cap,split_cost(l),l.observe,l.request,l.error]);
    let finished=finish(&[l.observe]);
    let common=[make_token(),l.observe,size::<usize>(),l.to_u64,l.binary,l.square,l.numeric,l.layout_new,l.layout_bytes,l.query03b];
    let normal=round(&[common[0],common[1],common[2],common[3],common[4],common[5],common[6],common[7],common[8],common[9],business,finished,l.error]);
    let fill=round(&[common[0],common[1],common[2],common[3],common[4],common[5],common[6],common[7],common[8],common[9],filled,finished,l.error]);
    let between=round(&[common[0],common[1],common[2],common[3],common[4],common[5],common[6],common[7],common[8],common[9],between,finished,l.error]);
    let late=round(&[common[0],common[1],common[2],common[3],common[4],common[5],common[6],common[7],common[8],common[9],business,finished,l.error,l.request]);
    [normal,fill,between,late]
}
pub(super) const fn compute(l:&Inputs)->Option<u64> {frame(&[],&parents(l))}
/// 统一Chost覆盖普通、填充、两助手间及末取消；E另加真实Runtime包络。
/// 全部十三来源/完整类型/受检乘加严格传播，O(1)，仅const消费，不代机器栈。
pub(super) const fn static_control()->Option<u64> {compute(&inputs())}
