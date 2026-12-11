//! 25父独参的终止/规划部分；每项由合同P/L/Ret手写，不调用生产frames。
use cosmos_foundation::{Error,ErrorCode,Result as R,CancellationState as State,CancellationToken as Tok};
use cosmos_diagnostics::*;
use cosmos_graph_schema::*;
use cosmos_graph_checker::{PreparedDirectedRenumberedGraph as Prep,DirectedRenumberedGraphResult as Obj};
use cosmos_index::Domain;
use cosmos_memory::{BufferLayout as X,SharedControlLayout as CL};
use cosmos_runtime::{ResourceLedger as LD,LedgerSnapshot as Snap,LedgerState};
use crate::{borrowed_bytes::BorrowedByteRange,renumbered_graph::{observed::{FailureSlot as FS,ObservedGraphFailure as OF},terminal::{raw::RawGraphInputs as Raw,planning_types::{PlanningProgress as PG,EntryPlan as EP,WorkspacePlan as WP}}}};
fn z<T>()->u128{core::mem::size_of::<T>()as u128}
fn m<T>()->u128{z::<R<T>>()+z::<T>()+z::<T>()+z::<Error>()}
fn c()->u128{z::<Option<u64>>()+z::<u64>()+z::<u64>()+z::<ErrorCode>()+z::<Error>()}
fn w()->u128{z::<&mut FS>()+z::<Module>()+z::<Site>()+z::<Position>()+z::<Trigger>()+z::<Input>()+z::<NumberFact>()}
fn topology(extra:bool)->u128{z::<u64>()+z::<Option<u64>>()+2*z::<usize>()+if extra{z::<usize>()}else{0}}
fn scalar(partial:bool)->u128{z::<PropertyDomain>()+z::<PropertyCoverage>()+z::<Option<u64>>()+z::<usize>()+z::<Option<usize>>()+if partial{z::<usize>()}else{0}}
fn origin()->u128{z::<GraphOriginCarrier>()+z::<Option<u64>>()+z::<u64>()+2*z::<usize>()}
fn reference(partial:bool)->u128{z::<GraphReferenceKind>()+2*z::<Option<u64>>()+z::<usize>()+z::<Option<usize>>()+if partial{z::<usize>()}else{0}}
fn declaration<T>()->u128{m::<T>()+z::<&T>()}
fn borrowed()->u128{
 z::<&Raw>()+z::<Option<&State>>()+z::<&mut FS>()+z::<[Option<BorrowedByteRange>;18]>()+z::<Option<BorrowedByteRange>>()+2*z::<&mut[Option<BorrowedByteRange>;18]>()+18*z::<&mut Option<BorrowedByteRange>>()+14*z::<&[u64]>()+3*z::<&[u8]>()+
 18*z::<R<Option<BorrowedByteRange>>>()+18*z::<Option<BorrowedByteRange>>()+18*z::<Error>()+19*w()+2*(z::<u64>()+2*z::<usize>())+3*topology(true)+2*scalar(false)+4*scalar(true)+4*origin()+reference(false)+2*reference(true)+z::<R<u64>>()+z::<u64>()+z::<Error>()+z::<R<u64>>()
}
fn workspace()->u128{4*z::<u64>()+z::<bool>()+z::<u64>()+3*c()+m::<usize>()+6*m::<X<u64>>()+3*m::<X<u8>>()+m::<DirectedRenumberedGraphLayout>()+m::<CL<u64>>()+z::<WP>()+z::<R<WP>>()}
fn dynamic()->u128{z::<&WP>()+6*z::<&X<u64>>()+3*z::<&X<u8>>()+z::<&DirectedRenumberedGraphLayout>()+z::<&CL<u64>>()+z::<X<u64>>()+z::<&X<u64>>()+11*z::<u64>()+15*c()+3*z::<bool>()+3*z::<u64>()+z::<R<u64>>()}
fn plan()->u128{z::<&Raw>()+z::<Option<&State>>()+z::<&mut PG>()+z::<&mut FS>()+m::<u64>()+3*z::<usize>()+3*c()+m::<WP>()+z::<&WP>()+2*m::<u64>()+2*c()+4*z::<Option<u64>>()+z::<EP>()+8*w()+8*topology(false)+4*z::<u64>()+z::<R<EP>>()}
fn inputs()->u128{
 z::<&Raw>()+z::<&LD>()+z::<Tok>()+z::<&mut FS>()+14*z::<&[u64]>()+3*z::<&[u8]>()+z::<R<()>>()+z::<Error>()+
 declaration::<DirectedGraphSource>()+z::<&Domain<VertexKind>>()+z::<&Domain<EdgeKind>>()+2*z::<u64>()+z::<Domain<OriginalSourceKind>>()+z::<&Domain<OriginalSourceKind>>()+
 declaration::<VertexU64PropertyView>()+declaration::<PartialVertexU64PropertyView>()+declaration::<EdgeU64PropertyView>()+declaration::<PartialEdgeU64PropertyView>()+declaration::<VertexOriginsView>()+declaration::<EdgeOriginsView>()+declaration::<EdgeVertexReferenceView>()+declaration::<PartialVertexEdgeReferenceView>()+declaration::<DirectedRenumberingRequest>()+
 z::<&mut FS>()+z::<R<Prep>>()+z::<Prep>()+z::<Error>()+11*w()+2*topology(true)+z::<u64>()+2*z::<usize>()+2*scalar(false)+2*scalar(true)+2*origin()+reference(false)+reference(true)+z::<R<Prep>>()
}
fn finish()->u128{z::<Prep>()+z::<&Raw>()+z::<&LD>()+z::<Tok>()+z::<u64>()+z::<core::result::Result<Obj,(Error,Prep)>>()+z::<Obj>()+z::<(Error,Prep)>()+z::<Error>()+z::<Prep>()+z::<Module>()+z::<Site>()+z::<Position>()+z::<Trigger>()+z::<Input>()+z::<NumberFact>()+z::<u64>()+z::<Option<u64>>()+2*z::<usize>()+z::<OF>()+z::<FS>()+z::<R<Obj>>()}
fn normalize()->u128{z::<FS>()+2*z::<OF>()+z::<Module>()+z::<Site>()+z::<Position>()+z::<Trigger>()+z::<Input>()+z::<NumberFact>()}
fn error_facts()->u128{z::<Error>()+2*z::<MissingFact>()+z::<ErrorFacts>()}
fn before_facts()->u128{z::<Error>()+z::<FS>()+z::<&PG>()+z::<OF>()+z::<Module>()+z::<Site>()+z::<Position>()+z::<Trigger>()+z::<Input>()+z::<NumberFact>()+z::<ErrorFacts>()+5*z::<Option<u64>>()+5*z::<NumberFact>()+z::<Resource>()+z::<Operation>()+z::<Publication>()+z::<Cleanup>()+z::<TerminalFailureFacts>()}
fn after_facts()->u128{z::<Error>()+z::<FS>()+z::<Snap>()+z::<u64>()+z::<Cleanup>()+z::<OF>()+z::<Module>()+z::<Site>()+z::<Position>()+z::<Trigger>()+z::<Input>()+z::<NumberFact>()+z::<ErrorFacts>()+z::<LedgerState>()+z::<LedgerStateFact>()+z::<SnapshotMoment>()+z::<NumberFact>()+z::<Resource>()+z::<Operation>()+z::<Publication>()+z::<TerminalFailureFacts>()}
fn before()->u128{z::<Error>()+z::<FS>()+z::<PG>()+z::<&PG>()+z::<TerminalFailureFacts>()+z::<&TerminalFailureFacts>()+z::<ReportOutcome>()+z::<R<Obj>>()}
fn after()->u128{z::<Error>()+z::<FS>()+z::<&LD>()+z::<u64>()+2*z::<R<()>>()+3*z::<Error>()+z::<Snap>()+z::<ErrorFacts>()+z::<Cleanup>()+z::<TerminalFailureFacts>()+z::<&TerminalFailureFacts>()+z::<ReportOutcome>()+z::<R<Obj>>()}
fn query()->u128{6*z::<u64>()+2*z::<R<u64>>()+2*z::<Error>()+z::<bool>()+z::<Option<u64>>()+z::<ErrorCode>()}
fn entry()->u128{
 2*z::<u64>()+14*z::<&[u64]>()+3*z::<&[u8]>()+z::<Option<&State>>()+z::<&State>()+z::<Tok>()+z::<R<()>>()+z::<Error>()+z::<Raw>()+z::<&Raw>()+
 4*z::<Option<u64>>()+z::<PG>()+z::<FS>()+z::<&mut PG>()+z::<&mut FS>()+m::<EP>()+m::<LD>()+z::<&LD>()+4*z::<Option<u64>>()+z::<PG>()+z::<FS>()+w()+topology(false)+z::<FS>()+z::<&mut FS>()+z::<R<Prep>>()+z::<Prep>()+z::<Error>()+z::<()>()+z::<R<Obj>>()
}
pub(super) fn all()->[u128;25]{let h=super::observed::helpers();[h[0],h[1],h[2],h[3],h[4],h[5],h[6],h[7],h[8],normalize(),error_facts(),h[9],h[10],borrowed(),workspace(),dynamic(),plan(),inputs(),finish(),before_facts(),after_facts(),before(),after(),query(),entry()]}
