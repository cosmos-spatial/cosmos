//! 十一个共用事实父的唯一H；原操作价及终止25父表共同消费，不复制权威。
use cosmos_foundation::{Error,ErrorCode};
use cosmos_diagnostics::{Module,Site,Position,Trigger,Input,NumberFact as NF,PropertyDomain,PropertyCoverage,GraphOriginCarrier,GraphReferenceKind};
use cosmos_graph_schema::{DirectedRenumberingRequest as Req,DirectedGraphSource as S,VertexKind as V,EdgeKind as E};
use cosmos_index::Domain;
use super::{observed::{ObservedGraphFailure as OF,FailureSlot as FS},cost::arithmetic::{size as s,sum}};

pub(super) const fn length_fact()->Option<u64>{sum(&[(1,s::<usize>()),(1,s::<Option<u64>>()),(1,s::<u64>()),(1,s::<NF>())])}
pub(super) const fn number_fact()->Option<u64>{sum(&[(1,s::<Option<u64>>()),(1,s::<u64>()),(1,s::<NF>())])}
pub(super) const fn endpoint_input()->Option<u64>{sum(&[(1,s::<u64>()),(2,s::<usize>()),(3,s::<NF>()),(1,s::<Input>())])}
pub(super) const fn topology_input()->Option<u64>{sum(&[(1,s::<u64>()),(1,s::<Option<u64>>()),(2,s::<usize>()),(6,s::<NF>()),(1,s::<Input>())])}
pub(super) const fn origins_input()->Option<u64>{sum(&[(2,s::<u64>()),(3,s::<Option<u64>>()),(5,s::<NF>()),(1,s::<Input>())])}
pub(super) const fn scalar_input()->Option<u64>{sum(&[(1,s::<PropertyDomain>()),(1,s::<PropertyCoverage>()),(1,s::<Option<u64>>()),(1,s::<usize>()),(1,s::<Option<usize>>()),(3,s::<NF>()),(1,s::<usize>()),(1,s::<Input>())])}
pub(super) const fn origin_column_input()->Option<u64>{sum(&[(1,s::<GraphOriginCarrier>()),(1,s::<Option<u64>>()),(1,s::<u64>()),(2,s::<usize>()),(4,s::<NF>()),(1,s::<Input>())])}
pub(super) const fn reference_input()->Option<u64>{sum(&[(1,s::<GraphReferenceKind>()),(2,s::<Option<u64>>()),(1,s::<usize>()),(1,s::<Option<usize>>()),(4,s::<NF>()),(1,s::<usize>()),(1,s::<Input>())])}
pub(super) const fn record_first_failure()->Option<u64>{sum(&[(1,s::<&mut FS>()),(1,s::<Module>()),(1,s::<Site>()),(1,s::<Position>()),(1,s::<Trigger>()),(1,s::<Input>()),(1,s::<NF>()),(1,s::<bool>()),(1,s::<OF>()),(1,s::<FS>()),(1,s::<()>())])}
pub(super) const fn request_topology_input()->Option<u64>{sum(&[(1,s::<&Req>()),(1,s::<&S>()),(1,s::<&Domain<V>>()),(1,s::<&Domain<E>>()),(2,s::<u64>()),(2,s::<&[u64]>()),(2,s::<usize>()),(1,s::<Option<u64>>()),(1,s::<Input>())])}
pub(super) const fn candidate_trigger()->Option<u64>{sum(&[(1,s::<Error>()),(1,s::<ErrorCode>()),(1,s::<bool>()),(1,s::<Trigger>())])}
pub(super) const fn all()->Option<u64>{sum(&[(1,length_fact()),(1,number_fact()),(1,endpoint_input()),(1,topology_input()),(1,origins_input()),(1,scalar_input()),(1,origin_column_input()),(1,reference_input()),(1,record_first_failure()),(1,request_topology_input()),(1,candidate_trigger())])}
