//! 规划/装配/输入声明的完整槽；失败事实与所有Result/匹配分别计量。
use cosmos_foundation::{Error,ErrorCode,Result as R,CancellationState as State,CancellationToken as Tok};
use cosmos_diagnostics::*;
use cosmos_graph_schema::*;
use cosmos_graph_checker::PreparedDirectedRenumberedGraph as Prep;
use cosmos_index::Domain;
use cosmos_memory::{BufferLayout as X,SharedControlLayout as CL};
use cosmos_runtime::ResourceLedger as LD;
use crate::borrowed_bytes::BorrowedByteRange;
use super::arithmetic::{s,sum};
use super::super::{raw::RawGraphInputs as Raw,planning_types::{WorkspacePlan as WP,EntryPlan as EP,PlanningProgress as PG}};
use super::super::super::observed::FailureSlot as FS;

pub(super) const fn m<T>()->Option<u64>{sum(&[(1,s::<R<T>>()),(2,s::<T>()),(1,s::<Error>())])}
pub(super) const fn c()->Option<u64>{sum(&[(1,s::<Option<u64>>()),(2,s::<u64>()),(1,s::<ErrorCode>()),(1,s::<Error>())])}
pub(super) const fn w()->Option<u64>{sum(&[(1,s::<&mut FS>()),(1,s::<Module>()),(1,s::<Site>()),(1,s::<Position>()),(1,s::<Trigger>()),(1,s::<Input>()),(1,s::<NumberFact>())])}
pub(super) const fn topology_args(extra_length:bool)->Option<u64>{sum(&[(1,s::<u64>()),(1,s::<Option<u64>>()),(2,s::<usize>()),(if extra_length{1}else{0},s::<usize>())])}
const fn scalar_args(partial:bool)->Option<u64>{sum(&[(1,s::<PropertyDomain>()),(1,s::<PropertyCoverage>()),(1,s::<Option<u64>>()),(1,s::<usize>()),(1,s::<Option<usize>>()),(if partial{1}else{0},s::<usize>())])}
const fn origin_args()->Option<u64>{sum(&[(1,s::<GraphOriginCarrier>()),(1,s::<Option<u64>>()),(1,s::<u64>()),(2,s::<usize>())])}
const fn reference_args(partial:bool)->Option<u64>{sum(&[(1,s::<GraphReferenceKind>()),(2,s::<Option<u64>>()),(1,s::<usize>()),(1,s::<Option<usize>>()),(if partial{1}else{0},s::<usize>())])}
pub(super) const fn borrowed()->Option<u64>{sum(&[
 (1,s::<&Raw>()),(1,s::<Option<&State>>()),(1,s::<&mut FS>()),(1,s::<[Option<BorrowedByteRange>;18]>()),(1,s::<Option<BorrowedByteRange>>()),
 (2,s::<&mut[Option<BorrowedByteRange>;18]>()),(18,s::<&mut Option<BorrowedByteRange>>()),(14,s::<&[u64]>()),(3,s::<&[u8]>()),
 (18,s::<R<Option<BorrowedByteRange>>>()),(18,s::<Option<BorrowedByteRange>>()),(18,s::<Error>()),
 (19,w()),(2,sum(&[(1,s::<u64>()),(2,s::<usize>())])),(3,topology_args(true)),
 (2,scalar_args(false)),(4,scalar_args(true)),(4,origin_args()),(1,reference_args(false)),(2,reference_args(true)),
 (1,s::<R<u64>>()),(1,s::<u64>()),(1,s::<Error>()),(1,s::<R<u64>>())
])}
pub(super) const fn workspace()->Option<u64>{sum(&[(4,s::<u64>()),(1,s::<bool>()),(1,s::<u64>()),(3,c()),(1,m::<usize>()),(6,m::<X<u64>>()),(3,m::<X<u8>>()),(1,m::<DirectedRenumberedGraphLayout>()),(1,m::<CL<u64>>()),(1,s::<WP>()),(1,s::<R<WP>>())])}
pub(super) const fn dynamic()->Option<u64>{sum(&[(1,s::<&WP>()),(6,s::<&X<u64>>()),(3,s::<&X<u8>>()),(1,s::<&DirectedRenumberedGraphLayout>()),(1,s::<&CL<u64>>()),(1,s::<X<u64>>()),(1,s::<&X<u64>>()),(11,s::<u64>()),(15,c()),(3,s::<bool>()),(3,s::<u64>()),(1,s::<R<u64>>())])}
pub(super) const fn plan()->Option<u64>{sum(&[(1,s::<&Raw>()),(1,s::<Option<&State>>()),(1,s::<&mut PG>()),(1,s::<&mut FS>()),(1,m::<u64>()),(3,s::<usize>()),(3,c()),(1,m::<WP>()),(1,s::<&WP>()),(2,m::<u64>()),(2,c()),(4,s::<Option<u64>>()),(1,s::<EP>()),(8,w()),(8,topology_args(false)),(4,s::<u64>()),(1,s::<R<EP>>())])}
const fn declaration<T>()->Option<u64>{sum(&[(1,m::<T>()),(1,s::<&T>())])}
pub(super) const fn inputs()->Option<u64>{sum(&[
 (1,s::<&Raw>()),(1,s::<&LD>()),(1,s::<Tok>()),(1,s::<&mut FS>()),(14,s::<&[u64]>()),(3,s::<&[u8]>()),(1,s::<R<()>>()),(1,s::<Error>()),
 (1,declaration::<DirectedGraphSource>()),(1,s::<&Domain<VertexKind>>()),(1,s::<&Domain<EdgeKind>>()),(2,s::<u64>()),(1,s::<Domain<OriginalSourceKind>>()),(1,s::<&Domain<OriginalSourceKind>>()),
 (1,declaration::<VertexU64PropertyView>()),(1,declaration::<PartialVertexU64PropertyView>()),(1,declaration::<EdgeU64PropertyView>()),(1,declaration::<PartialEdgeU64PropertyView>()),
 (1,declaration::<VertexOriginsView>()),(1,declaration::<EdgeOriginsView>()),(1,declaration::<EdgeVertexReferenceView>()),(1,declaration::<PartialVertexEdgeReferenceView>()),(1,declaration::<DirectedRenumberingRequest>()),
 (1,s::<&mut FS>()),(1,s::<R<Prep>>()),(1,s::<Prep>()),(1,s::<Error>()),(11,w()),
 (2,topology_args(true)),(1,sum(&[(1,s::<u64>()),(2,s::<usize>())])),(2,scalar_args(false)),(2,scalar_args(true)),(2,origin_args()),(1,reference_args(false)),(1,reference_args(true)),(1,s::<R<Prep>>())
])}
