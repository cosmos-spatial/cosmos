//! 公共20参数父，完整Raw/进展/准入和业务Result按真实作用域保守相加。
use cosmos_foundation::{Error,Result as R,CancellationState as State,CancellationToken as Tok};
use cosmos_graph_checker::{PreparedDirectedRenumberedGraph as Prep,DirectedRenumberedGraphResult as Obj};
use cosmos_runtime::ResourceLedger as LD;
use super::{arithmetic::{s,sum},planning_frames::{m,w,topology_args}};
use super::super::{raw::RawGraphInputs as Raw,planning_types::{EntryPlan as EP,PlanningProgress as PG}};
use super::super::super::observed::FailureSlot as FS;
pub(super) const fn entry()->Option<u64>{sum(&[
 (2,s::<u64>()),(14,s::<&[u64]>()),(3,s::<&[u8]>()),(1,s::<Option<&State>>()),
 (1,s::<&State>()),(1,s::<Tok>()),(1,s::<R<()>>()),(1,s::<Error>()),(1,s::<Raw>()),(1,s::<&Raw>()),
 (4,s::<Option<u64>>()),(1,s::<PG>()),(1,s::<FS>()),(1,s::<&mut PG>()),(1,s::<&mut FS>()),(1,m::<EP>()),
 (1,m::<LD>()),(1,s::<&LD>()),(4,s::<Option<u64>>()),(1,s::<PG>()),(1,s::<FS>()),(1,w()),(1,topology_args(false)),
 (1,s::<FS>()),(1,s::<&mut FS>()),(1,s::<R<Prep>>()),(1,s::<Prep>()),(1,s::<Error>()),(1,s::<()>()),(1,s::<R<Obj>>())
])}
