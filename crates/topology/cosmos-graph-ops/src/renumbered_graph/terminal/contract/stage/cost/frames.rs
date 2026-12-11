//! GREEN outer/worker、settle、planner/query的完整真实槽；Pending逻辑责任不入D。
use core::cell::Cell;
use cosmos_foundation::{Error,ErrorCode,Result as R,CancellationState as State,CancellationToken as Tok};
use cosmos_graph_checker::{PreparedDirectedRenumberedGraph as Prep,DirectedRenumberedGraphResult as Obj};
use cosmos_graph_schema::DirectedRenumberedGraphLayout as GL;
use cosmos_memory::{BufferLayout as X,SharedControlLayout as CL};
use cosmos_runtime::{ResourceLedger as LD,LedgerSnapshot as Snap,LedgerState as LS,PendingCharge as PC};
use super::{s,sum,Trace,Expected};
use super::super::types::{GreenWork,GreenEvidence,Settlement};
use super::super::super::super::raw::RawGraphInputs as Raw;
const fn m<T>()->Option<u64>{sum(&[(1,s::<R<T>>()),(2,s::<T>()),(1,s::<Error>())])}
const fn c()->Option<u64>{sum(&[(1,s::<Option<u64>>()),(2,s::<u64>()),(1,s::<ErrorCode>()),(1,s::<Error>())])}
const fn local_inputs()->Option<u64>{sum(&[(2,s::<[u64;1]>()),(2,s::<&[u64;1]>()),(2,s::<&[u64]>()),(1,s::<State>()),(1,s::<&State>()),(1,s::<Tok>())])}
pub(super) const fn planner()->Option<u64>{sum(&[(1,s::<u64>()),(1,m::<GL>()),(1,s::<&GL>()),(1,s::<X<u64>>()),(1,s::<&X<u64>>()),(1,m::<X<u64>>()),(1,s::<&X<u64>>()),(1,m::<CL<u64>>()),(1,s::<&CL<u64>>()),(3,s::<u64>()),(4,c()),(1,s::<bool>()),(1,s::<u64>()),(1,s::<R<u64>>())])}
pub(super) const fn settle()->Option<u64>{sum(&[(1,s::<&LD>()),(2,s::<Snap>()),(1,s::<LS>()),(2,s::<R<()>>()),(2,s::<Settlement>())])}
pub(super) const fn query()->Option<u64>{sum(&[(3,s::<Option<u64>>()),(9,s::<u64>()),(3,s::<ErrorCode>()),(4,s::<Error>()),(1,s::<bool>()),(2,s::<R<u64>>())])}
pub(super) const fn worker()->Option<u64>{sum(&[
 (2,s::<&[u64]>()),(1,s::<&LD>()),(1,s::<&State>()),(1,s::<Tok>()),(1,s::<u64>()),(1,s::<bool>()),(1,s::<&Cell<Trace>>()),
 (1,m::<Prep>()),(1,m::<PC>()),(2,s::<Snap>()),(2,s::<Option<PC>>()),(1,s::<PC>()),(1,s::<&[u64]>()),(1,s::<&[u8]>()),(1,s::<Raw>()),(1,s::<&Raw>()),(1,s::<Option<&Cell<Trace>>>()),
 (4,s::<()>()),(1,s::<R<Obj>>()),(1,s::<Obj>()),(1,s::<ErrorCode>()),(3,s::<Error>()),(1,s::<GreenWork>()),(1,s::<R<GreenWork>>())
])}
pub(super) const fn outer()->Option<u64>{sum(&[
 (1,s::<bool>()),(1,s::<u64>()),(3,m::<u64>()),(1,s::<u64>()),(1,c()),(1,m::<LD>()),(1,s::<&LD>()),(1,local_inputs()),(1,s::<Cell<Trace>>()),(1,s::<&Cell<Trace>>()),(2,s::<Trace>()),(1,s::<()>()),(1,s::<Expected>()),
 (1,m::<GreenWork>()),(1,s::<Settlement>()),(1,s::<R<()>>()),(1,s::<Snap>()),(1,s::<Error>()),(1,s::<GreenEvidence>()),(1,s::<R<GreenEvidence>>())
])}
