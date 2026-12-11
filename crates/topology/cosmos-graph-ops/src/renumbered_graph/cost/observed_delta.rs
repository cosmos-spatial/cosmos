//! 七组合父在原H上增加的真实记录/成功匹配/重借槽；完整恢复值不重复扣加。
use cosmos_foundation::{Error,Result as R};
use cosmos_diagnostics::{Module,Site,Position,Trigger,Input,NumberFact as NF,PropertyDomain,PropertyCoverage,GraphOriginCarrier,GraphReferenceKind};
use cosmos_graph_schema::{DirectedRenumberingRequest as Req,DirectedRenumberedGraphLayout as Layout,DirectedGraphSource as Source,VertexKind as V,EdgeKind as E};
use cosmos_index::PermutationView;
use cosmos_memory::{BufferLayout as X,Building,Frozen};
use cosmos_runtime::BudgetedBuffer;
use super::arithmetic::{size as s,sum};
use super::super::observed::FailureSlot as FS;
type B64=BudgetedBuffer<'static,u64,Building>;type B8=BudgetedBuffer<'static,u8,Building>;type F64=BudgetedBuffer<'static,u64,Frozen>;
type Shape=(u64,u64,u64,u64,u64);type MV=PermutationView<'static,'static,'static,'static,V>;type ME=PermutationView<'static,'static,'static,'static,E>;

const fn w()->Option<u64>{sum(&[(1,s::<&mut FS>()),(1,s::<Module>()),(1,s::<Site>()),(1,s::<Position>()),(1,s::<Trigger>()),(1,s::<Input>()),(1,s::<NF>())])}
const fn topology()->Option<u64>{sum(&[(1,w()),(1,s::<&Req>())])}
const fn endpoints()->Option<u64>{sum(&[(1,w()),(1,s::<u64>()),(2,s::<usize>())])}
const fn scalar_full()->Option<u64>{sum(&[(1,w()),(1,s::<PropertyDomain>()),(1,s::<PropertyCoverage>()),(1,s::<Option<u64>>()),(1,s::<usize>()),(1,s::<Option<usize>>())])}
const fn scalar_partial()->Option<u64>{sum(&[(1,scalar_full()),(1,s::<usize>())])}
const fn origins_all()->Option<u64>{sum(&[(1,w()),(2,s::<u64>()),(3,s::<Option<u64>>())])}
const fn origin()->Option<u64>{sum(&[(1,w()),(1,s::<GraphOriginCarrier>()),(1,s::<Option<u64>>()),(1,s::<u64>()),(2,s::<usize>())])}
const fn reference_full()->Option<u64>{sum(&[(1,w()),(1,s::<GraphReferenceKind>()),(2,s::<Option<u64>>()),(1,s::<usize>()),(1,s::<Option<usize>>())])}
const fn reference_partial()->Option<u64>{sum(&[(1,reference_full()),(1,s::<usize>())])}
const fn allocation<T:cosmos_memory::BufferElement>()->Option<u64>{sum(&[(1,s::<&X<T>>()),(1,s::<u64>()),(1,s::<NF>())])}
const fn propagate<T>()->Option<u64>{sum(&[(1,s::<&mut FS>()),(1,s::<T>()),(1,s::<Error>())])}

pub(super) const fn prepare()->Option<u64>{sum(&[(1,s::<&mut FS>()),(1,s::<()>()),(1,s::<Shape>()),(1,s::<Layout>()),(2,s::<X<u64>>()),(1,s::<usize>()),(1,s::<u64>()),(3,s::<X<u8>>()),(2,s::<B64>()),(3,s::<B8>()),(15,s::<Error>()),(1,propagate::<F64>()),(17,topology()),(2,allocation::<u64>()),(3,allocation::<u8>()),(1,s::<Error>())])}
pub(super) const fn construct()->Option<u64>{sum(&[(1,s::<&mut FS>()),(1,s::<()>()),(1,s::<Shape>()),(1,s::<X<u64>>()),(3,s::<B64>()),(1,s::<Source>()),(7,s::<Error>()),(2,propagate::<()>()),(8,topology()),(1,endpoints()),(3,allocation::<u64>()),(2,s::<usize>()),(2,s::<NF>())])}
pub(super) const fn endpoints_delta()->Option<u64>{sum(&[(1,s::<&mut FS>()),(2,s::<()>()),(1,s::<Shape>()),(1,s::<MV>()),(1,s::<ME>()),(5,s::<Error>()),(5,topology())])}
pub(super) const fn payload()->Option<u64>{sum(&[(1,s::<&mut FS>()),(8,s::<()>()),(1,s::<Shape>()),(1,s::<MV>()),(1,s::<ME>()),(11,s::<Error>()),(3,propagate::<()>()),(11,topology())])}
pub(super) const fn scalars()->Option<u64>{sum(&[(1,s::<&mut FS>()),(8,s::<()>()),(2,s::<X<u64>>()),(4,s::<B64>()),(14,s::<Error>()),(8,topology()),(2,scalar_full()),(4,scalar_partial()),(4,allocation::<u64>())])}
pub(super) const fn origins()->Option<u64>{sum(&[(1,s::<&mut FS>()),(6,s::<()>()),(4,s::<u64>()),(4,s::<X<u64>>()),(4,s::<B64>()),(18,s::<Error>()),(13,topology()),(1,origins_all()),(4,origin()),(4,allocation::<u64>()),(4,s::<u64>())])}
pub(super) const fn references()->Option<u64>{sum(&[(1,s::<&mut FS>()),(5,s::<()>()),(2,s::<X<u64>>()),(2,s::<B64>()),(9,s::<Error>()),(6,topology()),(1,reference_full()),(2,reference_partial()),(2,allocation::<u64>())])}
/// 保持公开prepare签名的薄包装；无报告、每次新slot，两个完整Result分别计量。
pub(super) const fn wrapper()->Option<u64>{sum(&[(1,s::<&Req>()),(1,s::<&cosmos_runtime::ResourceLedger>()),(1,s::<cosmos_foundation::CancellationToken>()),(1,s::<FS>()),(1,s::<&mut FS>()),(2,s::<R<cosmos_graph_checker::PreparedDirectedRenumberedGraph>>())])}
