use cosmos_foundation::{CancellationToken as Tok,Error,Result as R};
use cosmos_graph_schema::{DirectedRenumberingRequest as Request,DirectedRenumberedGraphCandidateView as Candidate,DirectedGraphSource as Source,VertexKind as V,EdgeKind as E,OriginalSourceKind as O,VertexU64PropertyView as VFull,PartialVertexU64PropertyView as VPart,EdgeU64PropertyView as EFull,PartialEdgeU64PropertyView as EPart,VertexOriginsView as VOrigins,EdgeOriginsView as EOrigins,EdgeVertexReferenceView as EVRef,PartialVertexEdgeReferenceView as VERef,TopologyCsrCandidateView as Csr};
use cosmos_index::{Domain,PermutationView,Position};
use cosmos_memory::{Building,Frozen,LoanBuffer,SharedBuffer};
use cosmos_runtime::{BudgetedBuffer,PreparedResult};
use super::super::{CheckedDirectedRenumberedGraph as Checked,PreparedDirectedRenumberedGraph as Prepared,DirectedRenumberedGraphResult as Obj,DirectedRenumberedGraphReader as Reader};
use super::arithmetic::{size as s,sum};
type Req=Request<'static,'static>;type Src=Source<'static>;type View=Candidate<'static>;type Shape=(u64,u64,u64,u64,u64);type A=&'static[u64];
type B64=BudgetedBuffer<'static,u64,Building>;type B8=BudgetedBuffer<'static,u8,Building>;type F64=BudgetedBuffer<'static,u64,Frozen>;type L64=LoanBuffer<'static,u64>;type L8=LoanBuffer<'static,u8>;
type MV=PermutationView<'static,'static,'static,'static,V>;type ME=PermutationView<'static,'static,'static,'static,E>;type PV=Position<'static,V>;type PE=Position<'static,E>;type PO=Position<'static,O>;
type VF=VFull<'static,'static,'static>;type VP=VPart<'static,'static,'static,'static>;type EF=EFull<'static,'static,'static>;type EP=EPart<'static,'static,'static,'static>;
type VO=VOrigins<'static,'static,'static,'static>;type EO=EOrigins<'static,'static,'static,'static>;type EV=EVRef<'static,'static,'static>;type VE=VERef<'static,'static,'static,'static>;
type C=Checked<'static,'static,'static,'static>;type P=Prepared<'static>;type RP=PreparedResult<'static,u64>;type SH=SharedBuffer<u64>;
type CR=core::result::Result<C,(Error,F64)>;type PR=core::result::Result<P,(Error,C)>;type FR=core::result::Result<Obj,(Error,P)>;
pub(super) const fn query()->Option<u64>{sum(&[(2,s::<Error>()),(2,s::<R<u64>>()),(4,s::<u64>()),(1,s::<bool>()),(1,s::<Option<u64>>())])}
pub(super) const fn prepare()->Option<u64>{sum(&[(2,s::<C>()),(2,s::<&Req>()),(1,s::<Tok<'_>>()),(1,s::<R<()>>()),(3,s::<Error>()),(3,s::<(Error,C)>()),(2,s::<*const Req>()),(1,s::<bool>()),(2,s::<F64>()),(1,s::<core::result::Result<RP,(Error,F64)>>()),(1,s::<RP>()),(1,s::<P>()),(1,s::<(Error,F64)>()),(1,s::<PR>())])}
pub(super) const fn finish()->Option<u64>{sum(&[(2,s::<P>()),(1,s::<Tok<'_>>()),(1,s::<R<()>>()),(2,s::<Error>()),(2,s::<(Error,P)>()),(2,s::<RP>()),(1,s::<core::result::Result<SH,(Error,RP)>>()),(1,s::<SH>()),(1,s::<Obj>()),(1,s::<(Error,RP)>()),(1,s::<FR>())])}
pub(super) const fn share()->Option<u64>{sum(&[(1,s::<&Obj>()),(1,s::<Tok<'_>>()),(1,s::<R<()>>()),(1,s::<&SH>()),(1,s::<R<SH>>()),(1,s::<SH>()),(1,s::<Obj>()),(1,s::<R<Obj>>()),(1,s::<Error>())])}
pub(super) const fn leaves()->Option<u64>{sum(&[(1,s::<A>()),(1,s::<usize>()),(1,s::<Option<&u64>>()),(1,s::<&u64>()),(1,s::<u64>()),(1,s::<Error>()),(1,s::<R<u64>>()),(1,s::<u64>()),(1,s::<core::result::Result<usize,core::num::TryFromIntError>>()),(1,s::<usize>()),(1,s::<core::num::TryFromIntError>()),(1,s::<Error>()),(1,s::<R<usize>>()),(1,s::<usize>()),(1,s::<core::result::Result<u64,core::num::TryFromIntError>>()),(1,s::<u64>()),(1,s::<core::num::TryFromIntError>()),(1,s::<Error>()),(1,s::<R<u64>>()),(2,s::<u64>()),(1,s::<Option<u64>>()),(1,s::<u64>()),(1,s::<Error>()),(1,s::<R<u64>>())])}
pub(super) const fn drops()->Option<u64>{sum(&[(1,s::<C>()),(1,s::<P>()),(1,s::<Obj>()),(1,s::<B64>()),(1,s::<B8>()),(1,s::<F64>()),(6,s::<()>())])}
pub(super) const fn all()->Option<u64>{sum(&[(1,query()),(1,prepare()),(1,finish()),(1,share()),(1,leaves()),(1,drops()),(1,super::frames_read::all())])}
