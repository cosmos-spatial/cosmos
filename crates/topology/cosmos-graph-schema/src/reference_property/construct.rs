use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use crate::{DirectedGraphSource, common};
use super::{EdgeVertexReferenceView, PartialVertexEdgeReferenceView};

impl<'s,'i,'v> EdgeVertexReferenceView<'s,'i,'v> {
    /// 观察取消，核完整边列形状并扫描每值小于真实V域长后建立借用视图。
    /// 原始形状/范围错为CandidateRejected，转换错原样传播；空列仍扫描一次。
    /// 精确整数，O(m)时间/O(1)控制空间；每步最多256，末步无尾轮询。
    /// 无分配/写入/unsafe/共享变更，不验证字段历史、端点保持或拥有发布。
    pub fn from_source(source:&'s DirectedGraphSource<'i>,values:&'v [u64],cancel:CancellationToken<'_>)->Result<Self>{
        let observed=common::observe(cancel);observed?;
        let carrier=source.edge_domain();let target=source.vertex_domain();
        let count64=carrier.len();let target_limit=target.len();
        let converted=common::to_usize(count64);let count=converted?;
        let actual_values=values.len();let invalid=actual_values!=count;
        if invalid{return Err(Error::new(ErrorCode::CandidateRejected));}
        let mut next=0;let next_ref=&mut next;
        loop{let stepped=super::full_step::step(values,target_limit,count,next_ref,cancel);let complete=stepped?;if complete{break;}}
        let assembled=Self{source,values};Ok(assembled)
    }
}
impl<'s,'i,'m,'v> PartialVertexEdgeReferenceView<'s,'i,'m,'v>{
    /// 先取消、值长、标记长，再融合扫描标记及Some目标范围；None不读载荷。
    /// 所有列仍须完整初始化；n>0/m=0全None合法，Some(0)候选拒绝。
    /// 标记非0/1或Some越界为CandidateRejected。O(n)时间/O(1)控制，
    /// 每步256且空步也观察，无尾轮询/分配/写入/unsafe/并发共享变更。
    pub fn from_source(source:&'s DirectedGraphSource<'i>,present:&'m [u8],values:&'v [u64],cancel:CancellationToken<'_>)->Result<Self>{
        let observed=common::observe(cancel);observed?;
        let carrier=source.vertex_domain();let target=source.edge_domain();
        let count64=carrier.len();let target_limit=target.len();
        let converted=common::to_usize(count64);let count=converted?;
        let actual_values=values.len();let mut invalid=actual_values!=count;
        if invalid{return Err(Error::new(ErrorCode::CandidateRejected));}
        let actual_presence=present.len();invalid=actual_presence!=count;
        if invalid{return Err(Error::new(ErrorCode::CandidateRejected));}
        let mut next=0;let next_ref=&mut next;
        loop{let stepped=super::partial_step::step(present,values,target_limit,count,next_ref,cancel);let complete=stepped?;if complete{break;}}
        let assembled=Self{source,present,values};Ok(assembled)
    }
}
