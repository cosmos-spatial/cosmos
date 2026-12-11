use cosmos_foundation::{Error,ErrorCode,Result};
use cosmos_graph_schema::{VertexKind,EdgeKind,OriginalSourceKind};
use cosmos_index::Position;
use super::{DirectedRenumberedGraphReader,read::{word,present,row_bounds},checked::add64};
impl DirectedRenumberedGraphReader<'_>{
    /// 载体先在本Reader的E域resolve，目标在本Reader的V域产生位置；O(1)，无申请。
    pub fn edge_vertex_reference<'x>(&'x self,edge:Position<'_,EdgeKind>)->Result<Position<'x,VertexKind>>{
        let source=&self.source;let carrier=source.edge_domain();let target=source.vertex_domain();let candidate=&self.candidate;
        let mut numeric=carrier.resolve(edge);let index=numeric?;let words_result=candidate.edge_vertex_targets();let words=words_result?;
        numeric=word(words,index);let target_index=numeric?;let position_result=target.position(target_index);let position=position_result?;Ok(position)
    }
    /// None仍先核本Reader的V身份；Some在本Reader的E域产生位置，不读取None载荷。
    pub fn vertex_edge_reference<'x>(&'x self,vertex:Position<'_,VertexKind>)->Result<Option<Position<'x,EdgeKind>>>{
        let source=&self.source;let carrier=source.vertex_domain();let target=source.edge_domain();let candidate=&self.candidate;
        let mut numeric=carrier.resolve(vertex);let index=numeric?;let presence_result=candidate.vertex_edge_present();let presence_words=presence_result?;
        let decoded=present(presence_words,index);let has=decoded?;if !has{return Ok(None);}
        let words_result=candidate.vertex_edge_targets();let words=words_result?;numeric=word(words,index);let target_index=numeric?;
        let position_result=target.position(target_index);let position=position_result?;let payload=Some(position);Ok(payload)
    }
}
