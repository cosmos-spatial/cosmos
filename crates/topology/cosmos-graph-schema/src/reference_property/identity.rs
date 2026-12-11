use cosmos_foundation::{Error, ErrorCode, Result};
use cosmos_index::Domain;
use crate::{DirectedGraphSource,VertexKind,EdgeKind};
use super::{EdgeVertexReferenceView,PartialVertexEdgeReferenceView};
/// 固定V后E比较两真实内嵌非ZST域；空/None不省略。O(1)，无重绑或写入。
fn check_source_pair(actual:&DirectedGraphSource<'_>,expected:&DirectedGraphSource<'_>)->Result<()>{
    let actual_v=actual.vertex_domain();let expected_v=expected.vertex_domain();
    let actual_v_ptr:*const Domain<VertexKind>=actual_v;let expected_v_ptr:*const Domain<VertexKind>=expected_v;
    let mut same=core::ptr::eq(actual_v_ptr,expected_v_ptr);if !same{return Err(Error::new(ErrorCode::ContractMismatch));}
    let actual_e=actual.edge_domain();let expected_e=expected.edge_domain();
    let actual_e_ptr:*const Domain<EdgeKind>=actual_e;let expected_e_ptr:*const Domain<EdgeKind>=expected_e;
    same=core::ptr::eq(actual_e_ptr,expected_e_ptr);if !same{return Err(Error::new(ErrorCode::ContractMismatch));}Ok(())
}
impl EdgeVertexReferenceView<'_,'_,'_>{
    /// 核真实双域身份，错源ContractMismatch；O(1)，无副作用。
    pub fn check_source(&self,expected:&DirectedGraphSource<'_>)->Result<()>{let actual=self.source;check_source_pair(actual,expected)}
}
impl PartialVertexEdgeReferenceView<'_,'_,'_,'_>{
    /// 全None同样核双域；错源ContractMismatch，O(1)，无副作用。
    pub fn check_source(&self,expected:&DirectedGraphSource<'_>)->Result<()>{let actual=self.source;check_source_pair(actual,expected)}
}
