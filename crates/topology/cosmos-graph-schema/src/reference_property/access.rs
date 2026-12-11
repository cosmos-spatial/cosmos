use cosmos_foundation::{Error,ErrorCode,Result};
use cosmos_index::Position;
use crate::{VertexKind,EdgeKind,common,property_presence::read_presence};
use super::{EdgeVertexReferenceView,PartialVertexEdgeReferenceView};
impl<'s> EdgeVertexReferenceView<'s,'_,'_>{
    /// 真实边域长，O(1)，不证明动态容量或业务历史。
    pub fn len(&self)->u64{let source=self.source;let carrier=source.edge_domain();carrier.len()}
    /// 先resolve真实边载体，再从真实V域形成目标；返回值仅借Source。
    /// 外载体ContractMismatch，合法视图内部破坏IIV。O(1)，精确整数，
    /// 无取消/申请/写入/共享变更；不延长该字段成员关系证明。
    pub fn read(&self,edge:Position<'_,EdgeKind>)->Result<Position<'s,VertexKind>>{
        let source=self.source;let carrier=source.edge_domain();let target=source.vertex_domain();
        let resolved=carrier.resolve(edge);let index64=resolved?;let converted=common::to_usize(index64);let index=converted?;
        let fetched=common::read64(self.values,index);let value=fetched?;target.position(value)
    }
}
impl<'s> PartialVertexEdgeReferenceView<'s,'_,'_,'_>{
    /// 真实顶点域长，包含None；O(1)，无副作用。
    pub fn len(&self)->u64{let source=self.source;let carrier=source.vertex_domain();carrier.len()}
    /// None也先resolve载体；Some从真实E域形成目标，None不读payload。
    /// 外载体ContractMismatch，内部坏标记/范围IIV。O(1)，精确整数，
    /// 无取消/申请/共享写；Some(0)与None不同，返回目标仅借Source。
    pub fn read(&self,vertex:Position<'_,VertexKind>)->Result<Option<Position<'s,EdgeKind>>>{
        let source=self.source;let carrier=source.vertex_domain();let target=source.edge_domain();
        let resolved=carrier.resolve(vertex);let index64=resolved?;let converted=common::to_usize(index64);let index=converted?;
        let marked=read_presence(self.present,index);let marker=marked?;
        let answer=match marker{0=>None,1=>{let fetched=common::read64(self.values,index);let value=fetched?;let positioned=target.position(value);let position=positioned?;Some(position)},_=>return Err(Error::new(ErrorCode::InternalInvariantViolation))};Ok(answer)
    }
}
