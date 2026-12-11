//! 完整父类型/次数审计表的u128展开；不读取新生产A常量或新组合函数。
#![allow(dead_code,unused_imports)]
use cosmos_foundation::{CancellationState as State,CancellationToken as Tok,Error,ErrorCode,Result as R};
use cosmos_graph_schema::*;
use cosmos_graph_checker::{DirectedRenumberedGraphResult as Obj,PreparedDirectedRenumberedGraph as Prep};
use cosmos_index::Domain;
use cosmos_memory::{BufferLayout,SharedControlLayout};
use cosmos_runtime::{ResourceLedger,LedgerSnapshot};
use super::{planning::{Plan,Peak},finish::Outcome};
type A=&'static[u64];type A8=&'static[u8];type X64=BufferLayout<u64>;type X8=BufferLayout<u8>;type SC=SharedControlLayout<u64>;type S=DirectedGraphSource<'static>;type Req=DirectedRenumberingRequest<'static,'static>;
type VF=VertexU64PropertyView<'static,'static,'static>;type VP=PartialVertexU64PropertyView<'static,'static,'static,'static>;type EF=EdgeU64PropertyView<'static,'static,'static>;type EP=PartialEdgeU64PropertyView<'static,'static,'static,'static>;type VO=VertexOriginsView<'static,'static,'static,'static>;type EO=EdgeOriginsView<'static,'static,'static,'static>;type EV=EdgeVertexReferenceView<'static,'static,'static>;type VE=PartialVertexEdgeReferenceView<'static,'static,'static,'static>;
use super::reference_arithmetic::{size as s,sum};
pub const fn h_outer()->u128{sum(&[(14,s::<u64>()),(14,s::<A>()),(3,s::<A8>()),(1,s::<&State>()),(1,s::<Tok<'_>>()),(1,s::<R<()>>()),(3,s::<Error>()),(1,s::<usize>()),(1,s::<Option<u64>>()),(1,s::<R<u64>>()),(1,s::<R<Plan>>()),(1,s::<Plan>()),(1,s::<&Plan>()),(1,s::<R<Peak>>()),(1,s::<Peak>()),(1,s::<(u64,u64)>()),(1,s::<R<ResourceLedger>>()),(1,s::<ResourceLedger>()),(1,s::<&ResourceLedger>()),(1,s::<R<Prep<'static>>>()),(2,s::<R<Outcome>>())])}
pub const fn h_borrowed()->u128{sum(&[(14,s::<A>()),(3,s::<A8>()),(3,s::<u64>()),(1,s::<usize>()),(1,s::<Option<u64>>()),(2,s::<R<u64>>()),(2,s::<Error>())])}
pub const fn h_column64()->u128{sum(&[(1,s::<A>()),(2,s::<usize>()),(2,s::<u64>()),(1,s::<Option<u64>>()),(2,s::<R<u64>>()),(2,s::<Error>())])}
pub const fn h_column8()->u128{sum(&[(1,s::<A8>()),(2,s::<usize>()),(2,s::<u64>()),(1,s::<Option<u64>>()),(2,s::<R<u64>>()),(2,s::<Error>())])}
pub const fn h_plan()->u128{sum(&[(8,s::<u64>()),(2,s::<Error>()),(1,s::<bool>()),(1,s::<R<usize>>()),(1,s::<usize>()),(1,s::<Option<u64>>()),(1,s::<R<u64>>()),(1,s::<R<X64>>()),(1,s::<R<X8>>()),(6,s::<X64>()),(3,s::<X8>()),(1,s::<R<DirectedRenumberedGraphLayout>>()),(1,s::<DirectedRenumberedGraphLayout>()),(1,s::<R<SC>>()),(1,s::<SC>()),(1,s::<Plan>()),(1,s::<R<Plan>>())])}
pub const fn h_bound()->u128{sum(&[(1,s::<&Plan>()),(6,s::<&X64>()),(3,s::<&X8>()),(1,s::<&DirectedRenumberedGraphLayout>()),(1,s::<&SC>()),(1,s::<X64>()),(1,s::<&X64>()),(22,s::<u64>()),(1,s::<bool>()),(1,s::<Option<u64>>()),(1,s::<R<u64>>()),(2,s::<Error>()),(1,s::<Peak>()),(1,s::<R<Peak>>())])}
pub const fn h_inputs()->u128{sum(&[(2,s::<u64>()),(14,s::<A>()),(3,s::<A8>()),(1,s::<&ResourceLedger>()),(1,s::<Tok<'_>>()),(1,s::<R<()>>()),(1,s::<R<S>>()),(1,s::<S>()),(1,s::<&S>()),(1,s::<Domain<OriginalSourceKind>>()),(1,s::<&Domain<OriginalSourceKind>>()),(1,s::<R<VF>>()),(1,s::<VF>()),(1,s::<&VF>()),(1,s::<R<VP>>()),(1,s::<VP>()),(1,s::<&VP>()),(1,s::<R<EF>>()),(1,s::<EF>()),(1,s::<&EF>()),(1,s::<R<EP>>()),(1,s::<EP>()),(1,s::<&EP>()),(1,s::<R<VO>>()),(1,s::<VO>()),(1,s::<&VO>()),(1,s::<R<EO>>()),(1,s::<EO>()),(1,s::<&EO>()),(1,s::<R<EV>>()),(1,s::<EV>()),(1,s::<&EV>()),(1,s::<R<VE>>()),(1,s::<VE>()),(1,s::<&VE>()),(1,s::<R<Req>>()),(1,s::<Req>()),(1,s::<&Req>()),(2,s::<R<Prep<'static>>>()),(1,s::<Error>())])}
pub const fn h_finish()->u128{sum(&[(1,s::<R<Prep<'static>>>()),(1,s::<&ResourceLedger>()),(1,s::<Tok<'_>>()),(1,s::<Prep<'static>>()),(1,s::<core::result::Result<Obj,(Error,Prep<'static>)>>()),(1,s::<Obj>()),(1,s::<(Error,Prep<'static>)>()),(3,s::<Error>()),(1,s::<Prep<'static>>()),(1,s::<R<Obj>>()),(1,s::<&R<Obj>>()),(1,s::<bool>()),(1,s::<R<()>>()),(1,s::<LedgerSnapshot>()),(1,s::<Outcome>()),(1,s::<R<Outcome>>())])}
pub const fn h_query()->u128{sum(&[(2,s::<Error>()),(2,s::<R<u64>>()),(4,s::<u64>()),(1,s::<bool>()),(1,s::<Option<u64>>())])}
pub const fn h_observe()->u128{sum(&[(1,s::<Tok<'_>>()),(1,s::<bool>()),(1,s::<Error>()),(1,s::<R<()>>())])}
pub const fn parent()->u128{sum(&[(1,h_outer()),(1,h_borrowed()),(1,h_column64()),(1,h_column8()),(1,h_plan()),(1,h_bound()),(1,h_inputs()),(1,h_finish()),(1,h_query()),(1,h_observe())])}
