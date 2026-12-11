use cosmos_foundation::{Error,ErrorCode,Result};
use cosmos_graph_schema::{VertexKind,EdgeKind,OriginalSourceKind};
use cosmos_index::Position;
use super::{DirectedRenumberedGraphReader,read::{word,present,row_bounds},checked::add64};
impl DirectedRenumberedGraphReader<'_>{
    /// 实际载体先resolve，再核已认证行边界，空行返回0；O(1)，无申请。
    pub fn vertex_origin_count(&self,entity:Position<'_,VertexKind>)->Result<u64>{
        let source=&self.source;let carrier=source.vertex_domain();let candidate=&self.candidate;
        let numeric=carrier.resolve(entity);let row=numeric?;let offsets_result=candidate.vertex_origin_offsets();let offsets=offsets_result?;
        let targets_result=candidate.vertex_origin_targets();let targets=targets_result?;let bounds_result=row_bounds(offsets,targets,row);let bounds=bounds_result?;
        let(start,end)=bounds;let count=end-start;Ok(count)
    }
    /// 先载体身份、再内部边界、再occurrence；越界返回ResultIndexOutOfRange，
    /// 两上下文None，拒绝前不算start+occurrence或读取目标。O(1)，无申请。
    pub fn vertex_origin_at<'x>(&'x self,entity:Position<'_,VertexKind>,occurrence:u64)->Result<Position<'x,OriginalSourceKind>>{
        let source=&self.source;let carrier=source.vertex_domain();let target=&self.originals;let candidate=&self.candidate;
        let mut numeric=carrier.resolve(entity);let row=numeric?;let offsets_result=candidate.vertex_origin_offsets();let offsets=offsets_result?;
        let targets_result=candidate.vertex_origin_targets();let targets=targets_result?;let bounds_result=row_bounds(offsets,targets,row);let bounds=bounds_result?;
        let(start,end)=bounds;let count=end-start;let invalid=occurrence>=count;
        if invalid{let error=Error::new(ErrorCode::ResultIndexOutOfRange);return Err(error);}
        numeric=add64(start,occurrence);let slot=numeric?;numeric=word(targets,slot);let target_index=numeric?;
        let position_result=target.position(target_index);let position=position_result?;Ok(position)
    }
    /// 实际载体先resolve，再核已认证行边界，空行返回0；O(1)，无申请。
    pub fn edge_origin_count(&self,entity:Position<'_,EdgeKind>)->Result<u64>{
        let source=&self.source;let carrier=source.edge_domain();let candidate=&self.candidate;
        let numeric=carrier.resolve(entity);let row=numeric?;let offsets_result=candidate.edge_origin_offsets();let offsets=offsets_result?;
        let targets_result=candidate.edge_origin_targets();let targets=targets_result?;let bounds_result=row_bounds(offsets,targets,row);let bounds=bounds_result?;
        let(start,end)=bounds;let count=end-start;Ok(count)
    }
    /// 先载体身份、再内部边界、再occurrence；越界返回ResultIndexOutOfRange，
    /// 两上下文None，拒绝前不算start+occurrence或读取目标。O(1)，无申请。
    pub fn edge_origin_at<'x>(&'x self,entity:Position<'_,EdgeKind>,occurrence:u64)->Result<Position<'x,OriginalSourceKind>>{
        let source=&self.source;let carrier=source.edge_domain();let target=&self.originals;let candidate=&self.candidate;
        let mut numeric=carrier.resolve(entity);let row=numeric?;let offsets_result=candidate.edge_origin_offsets();let offsets=offsets_result?;
        let targets_result=candidate.edge_origin_targets();let targets=targets_result?;let bounds_result=row_bounds(offsets,targets,row);let bounds=bounds_result?;
        let(start,end)=bounds;let count=end-start;let invalid=occurrence>=count;
        if invalid{let error=Error::new(ErrorCode::ResultIndexOutOfRange);return Err(error);}
        numeric=add64(start,occurrence);let slot=numeric?;numeric=word(targets,slot);let target_index=numeric?;
        let position_result=target.position(target_index);let position=position_result?;Ok(position)
    }
}
