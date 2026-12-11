use cosmos_foundation::{Error,ErrorCode,Result};
use cosmos_graph_schema::{VertexKind,EdgeKind,OriginalSourceKind};
use cosmos_index::Position;
use super::{DirectedRenumberedGraphReader,read::{word,present,row_bounds},checked::add64};
impl DirectedRenumberedGraphReader<'_>{
    /// 裸旧序号先核固定域长，再读最终q；越界ResultIndexOutOfRange且无q访问。
    /// 成功仅在本Reader真实新域产生位置，不复活旧输入身份；O(1)，无申请。
    pub fn new_vertex_from_old_ordinal<'x>(&'x self,old:u64)->Result<Position<'x,VertexKind>>{
        let source=&self.source;let target=source.vertex_domain();let candidate=&self.candidate;let length=target.len();let invalid=old>=length;
        if invalid{let error=Error::new(ErrorCode::ResultIndexOutOfRange);return Err(error);}
        let words_result=candidate.vertex_inverse();let words=words_result?;let numeric=word(words,old);let index=numeric?;
        let position_result=target.position(index);let position=position_result?;Ok(position)
    }
    /// 裸旧序号先核固定域长，再读最终q；越界ResultIndexOutOfRange且无q访问。
    /// 成功仅在本Reader真实新域产生位置，不复活旧输入身份；O(1)，无申请。
    pub fn new_edge_from_old_ordinal<'x>(&'x self,old:u64)->Result<Position<'x,EdgeKind>>{
        let source=&self.source;let target=source.edge_domain();let candidate=&self.candidate;let length=target.len();let invalid=old>=length;
        if invalid{let error=Error::new(ErrorCode::ResultIndexOutOfRange);return Err(error);}
        let words_result=candidate.edge_inverse();let words=words_result?;let numeric=word(words,old);let index=numeric?;
        let position_result=target.position(index);let position=position_result?;Ok(position)
    }
}
