//! 直接可靠元数据的有限投影；不在错误后补查shape、不猜坏元素或身份。
use cosmos_foundation::{Error,ErrorCode};
use cosmos_diagnostics::{NumberFact as NF,Input,PropertyDomain,PropertyCoverage,GraphOriginCarrier,GraphReferenceKind,Trigger};
use cosmos_graph_schema::DirectedRenumberingRequest;

/// 长度不能表示时仅降为Unavailable，不制造新的业务Error；O(1)，精确整数。
pub(super) fn length_fact(length:usize)->NF{let converted=cosmos_foundation::checked::checked_usize_to_u64(length);match converted{Some(matched)=>NF::Known(matched),None=>NF::Unavailable}}
/// 已成功计算值与未知严格区分；O(1)，不将None当零。
pub(super) fn number_fact(value:Option<u64>)->NF{match value{Some(matched)=>NF::Known(matched),None=>NF::Unavailable}}
pub(super) fn endpoint_input(declared_vertices:u64,sources_len:usize,targets_len:usize)->Input{
 let declared_vertices=NF::Known(declared_vertices);let sources_len=length_fact(sources_len);let targets_len=length_fact(targets_len);Input::GraphEndpoints{declared_vertices,sources_len,targets_len}
}
pub(super) fn topology_input(n:u64,m:Option<u64>,p_v_len:usize,p_e_len:usize)->Input{
 let old_vertices=NF::Known(n);let new_vertices=NF::Known(n);let old_edges=number_fact(m);let new_edges=number_fact(m);let vertex_permutation_len=length_fact(p_v_len);let edge_permutation_len=length_fact(p_e_len);Input::GraphTopology{old_vertices,new_vertices,old_edges,new_edges,vertex_permutation_len,edge_permutation_len}
}
pub(super) fn origins_input(n:u64,m:Option<u64>,r:u64,lv:Option<u64>,le:Option<u64>)->Input{
 let vertices=NF::Known(n);let edges=number_fact(m);let original_count=NF::Known(r);let vertex_occurrences=number_fact(lv);let edge_occurrences=number_fact(le);Input::GraphOrigins{vertices,edges,original_count,vertex_occurrences,edge_occurrences}
}
pub(super) fn scalar_input(domain:PropertyDomain,coverage:PropertyCoverage,carrier_count:Option<u64>,values_len:usize,presence_len:Option<usize>)->Input{
 let domain_len=number_fact(carrier_count);let values_len=length_fact(values_len);let presence_len=match presence_len{Some(matched_presence_len)=>length_fact(matched_presence_len),None=>NF::NotApplicable};Input::GraphProperty{domain,coverage,domain_len,values_len,presence_len}
}
pub(super) fn origin_column_input(carrier:GraphOriginCarrier,carrier_count:Option<u64>,original_count:u64,offsets_len:usize,targets_len:usize)->Input{
 let carrier_count=number_fact(carrier_count);let original_count=NF::Known(original_count);let offsets_len=length_fact(offsets_len);let targets_len=length_fact(targets_len);Input::GraphOriginColumn{carrier,carrier_count,original_count,offsets_len,targets_len}
}
pub(super) fn reference_input(kind:GraphReferenceKind,carrier_count:Option<u64>,target_count:Option<u64>,values_len:usize,presence_len:Option<usize>)->Input{
 let carrier_count=number_fact(carrier_count);let target_count=number_fact(target_count);let values_len=length_fact(values_len);let presence_len=match presence_len{Some(matched_presence_len)=>length_fact(matched_presence_len),None=>NF::NotApplicable};Input::GraphReferenceColumn{kind,carrier_count,target_count,values_len,presence_len}
}
/// 只读取仍有效Request的固定getter，失败后不再调用可失败shape；O(1)。
pub(super) fn request_topology_input(request:&DirectedRenumberingRequest<'_,'_>)->Input{
 let source=request.old_source();let vertices=source.vertex_domain();let edges=source.edge_domain();let n=vertices.len();let m=edges.len();let p_v=request.requested_p_v();let p_e=request.requested_p_e();let p_v_len=p_v.len();let p_e_len=p_e.len();let m_fact=Some(m);topology_input(n,m_fact,p_v_len,p_e_len)
}
/// 仅真实CandidateRejected标为候选检查拒绝，其余深层原因不反推；O(1)。
pub(super) fn candidate_trigger(error:Error)->Trigger{let code=error.code;let rejected=match code{ErrorCode::CandidateRejected=>true,_=>false};if rejected{Trigger::CandidateCheck}else{Trigger::Unavailable}}
