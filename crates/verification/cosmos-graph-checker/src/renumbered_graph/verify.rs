use cosmos_foundation::{CancellationToken,Error,ErrorCode,Result};
use cosmos_graph_schema::{DirectedRenumberingRequest,DirectedRenumberedGraphCandidateView,DirectedGraphSource};
use cosmos_index::check_permutation;
use cosmos_memory::{Building,Frozen};
use cosmos_runtime::BudgetedBuffer;
use super::checked::{observe,read64};

/// 从同一最终块重建Source及两真map，独立覆盖p/q、全部旁列和完整CSR。
/// 不调用Producer或复用其状态；先指定头再decode，空域仍真实绑定。
/// 错候选CandidateRejected，设施/取消原传；O(n+m+LV+LE)/O(1)，无申请或写入候选。
pub(super) fn verify_frozen(request:&DirectedRenumberingRequest<'_,'_>,candidate:&BudgetedBuffer<'_,u64,Frozen>,
    qv:&mut BudgetedBuffer<'_,u64,Building>,qe:&mut BudgetedBuffer<'_,u64,Building>,bitmap:&mut BudgetedBuffer<'_,u8,Building>,
    vertex_lane:&mut BudgetedBuffer<'_,u8,Building>,edge_lane:&mut BudgetedBuffer<'_,u8,Building>,cancel:CancellationToken<'_>)->Result<()>{
    let mut operation=observe(cancel);operation?;
    let shape_result=request.shape();let shape=shape_result?;let(n,m,r,lv,le)=shape;
    let packed=candidate.as_slice();
    if packed.len()<2{return Err(Error::new(ErrorCode::CandidateRejected));}
    let mut numeric=read64(packed,0);let header_n=numeric?;numeric=read64(packed,1);let header_m=numeric?;
    let mut invalid=header_n!=n||header_m!=m;
    if invalid{let error=Error::new(ErrorCode::CandidateRejected);return Err(error);}
    let decoded=DirectedRenumberedGraphCandidateView::from_packed(packed,cancel);let view=decoded?;let view_ref=&view;
    let second_shape_result=view_ref.shape();let second_shape=second_shape_result?;let(n2,m2,r2,lv2,le2)=second_shape;
    invalid=n2!=n||m2!=m||r2!=r||lv2!=lv||le2!=le;
    if invalid{let error=Error::new(ErrorCode::CandidateRejected);return Err(error);}
    operation=super::scratch::preflight_scratch(shape,qv,qe,bitmap,vertex_lane,edge_lane,cancel);operation?;
    let source_words_result=view_ref.sources();let source_words=source_words_result?;
    let target_words_result=view_ref.targets();let target_words=target_words_result?;
    let source_result=DirectedGraphSource::new(n,source_words,target_words,cancel);let source=source_result?;let source_ref=&source;
    let old=request.old_source();let old_v=old.vertex_domain();let old_e=old.edge_domain();
    let new_v=source_ref.vertex_domain();let new_e=source_ref.edge_domain();
    let pv=request.requested_p_v();let pe=request.requested_p_e();
    let mut qv_loan=qv.loan();let mut qe_loan=qe.loan();
    let vertex_result=check_permutation(old_v,new_v,pv,&mut qv_loan,bitmap.loan(),cancel);let vertex_map=vertex_result?;let vertex_map_ref=&vertex_map;
    let edge_result=check_permutation(old_e,new_e,pe,&mut qe_loan,bitmap.loan(),cancel);let edge_map=edge_result?;let edge_map_ref=&edge_map;
    let stored_pv_result=view_ref.vertex_order();let stored_pv=stored_pv_result?;
    let stored_qv_result=view_ref.vertex_inverse();let stored_qv=stored_qv_result?;
    let stored_pe_result=view_ref.edge_order();let stored_pe=stored_pe_result?;
    let stored_qe_result=view_ref.edge_inverse();let stored_qe=stored_qe_result?;
    operation=super::mappings::check_mapping(old_v,new_v,vertex_map_ref,pv,stored_pv,stored_qv,cancel);operation?;
    operation=super::mappings::check_mapping(old_e,new_e,edge_map_ref,pe,stored_pe,stored_qe,cancel);operation?;
    operation=super::scalars::verify_scalars(request,source_ref,vertex_map_ref,edge_map_ref,view_ref,vertex_lane,edge_lane,cancel);operation?;
    operation=super::origins::verify_origins(request,source_ref,vertex_map_ref,edge_map_ref,view_ref,cancel);operation?;
    operation=super::references::verify_references(request,source_ref,vertex_map_ref,edge_map_ref,view_ref,vertex_lane,cancel);operation?;
    operation=super::csr::verify_csr(source_ref,view_ref,cancel);operation?;
    Ok(())
}
