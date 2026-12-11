use cosmos_foundation::{Error,ErrorCode,Result};
use cosmos_graph_schema::{VertexKind,EdgeKind,OriginalSourceKind};
use cosmos_index::Position;
use super::{DirectedRenumberedGraphReader,read::{word,present,row_bounds},checked::add64};
impl DirectedRenumberedGraphReader<'_>{
    /// 先实际载体域resolve，再读最终声明段；错域ContractMismatch，O(1)，无申请。
    pub fn vertex_full(&self,carrier:Position<'_,VertexKind>)->Result<u64>{
        let source=&self.source;let domain=source.vertex_domain();let candidate=&self.candidate;
        let mut numeric=domain.resolve(carrier);let index=numeric?;let words_result=candidate.vertex_full();let words=words_result?;
        numeric=word(words,index);let value=numeric?;Ok(value)
    }
    /// 先实际载体域resolve，再读最终声明段；错域ContractMismatch，O(1)，无申请。
    pub fn edge_full(&self,carrier:Position<'_,EdgeKind>)->Result<u64>{
        let source=&self.source;let domain=source.edge_domain();let candidate=&self.candidate;
        let mut numeric=domain.resolve(carrier);let index=numeric?;let words_result=candidate.edge_full();let words=words_result?;
        numeric=word(words,index);let value=numeric?;Ok(value)
    }
    /// 先实际载体域resolve，再读最终声明段；错域ContractMismatch，O(1)，无申请。
    pub fn old_vertex_ordinal(&self,carrier:Position<'_,VertexKind>)->Result<u64>{
        let source=&self.source;let domain=source.vertex_domain();let candidate=&self.candidate;
        let mut numeric=domain.resolve(carrier);let index=numeric?;let words_result=candidate.vertex_order();let words=words_result?;
        numeric=word(words,index);let value=numeric?;Ok(value)
    }
    /// 先实际载体域resolve，再读最终声明段；错域ContractMismatch，O(1)，无申请。
    pub fn old_edge_ordinal(&self,carrier:Position<'_,EdgeKind>)->Result<u64>{
        let source=&self.source;let domain=source.edge_domain();let candidate=&self.candidate;
        let mut numeric=domain.resolve(carrier);let index=numeric?;let words_result=candidate.edge_order();let words=words_result?;
        numeric=word(words,index);let value=numeric?;Ok(value)
    }
    /// None同样先核实际域；只读精确0/1，None不解释payload，O(1)，无申请。
    pub fn vertex_partial(&self,carrier:Position<'_,VertexKind>)->Result<Option<u64>>{
        let source=&self.source;let domain=source.vertex_domain();let candidate=&self.candidate;
        let mut numeric=domain.resolve(carrier);let index=numeric?;let present_result=candidate.vertex_present();let present_words=present_result?;
        let decoded=present(present_words,index);let has=decoded?;if !has{return Ok(None);}
        let value_result=candidate.vertex_partial();let value_words=value_result?;numeric=word(value_words,index);let value=numeric?;
        let payload=Some(value);Ok(payload)
    }
    /// None同样先核实际域；只读精确0/1，None不解释payload，O(1)，无申请。
    pub fn edge_partial(&self,carrier:Position<'_,EdgeKind>)->Result<Option<u64>>{
        let source=&self.source;let domain=source.edge_domain();let candidate=&self.candidate;
        let mut numeric=domain.resolve(carrier);let index=numeric?;let present_result=candidate.edge_present();let present_words=present_result?;
        let decoded=present(present_words,index);let has=decoded?;if !has{return Ok(None);}
        let value_result=candidate.edge_partial();let value_words=value_result?;numeric=word(value_words,index);let value=numeric?;
        let payload=Some(value);Ok(payload)
    }
}
