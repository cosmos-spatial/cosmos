use cosmos_foundation::Result;
use cosmos_index::Domain;
use crate::{DirectedGraphSource,OriginalSourceKind};
use super::{VertexOriginsView,EdgeOriginsView};
impl VertexOriginsView<'_,'_,'_,'_>{
    /// 先核实际图域，再核固定R身份，含零实体/零出现；错为ContractMismatch。
    /// O(1)/O(1)，只读且无申请，不重绑或认证业务历史。
    pub fn check_binding(&self,source:&DirectedGraphSource<'_>,originals:&Domain<OriginalSourceKind>)->Result<()>{
        let actual=source.vertex_domain();let relation=&self.relation;
        relation.check_domains(actual,originals)
    }
}

impl EdgeOriginsView<'_,'_,'_,'_>{
    /// 先核实际图域，再核固定R身份，含零实体/零出现；错为ContractMismatch。
    /// O(1)/O(1)，只读且无申请，不重绑或认证业务历史。
    pub fn check_binding(&self,source:&DirectedGraphSource<'_>,originals:&Domain<OriginalSourceKind>)->Result<()>{
        let actual=source.edge_domain();let relation=&self.relation;
        relation.check_domains(actual,originals)
    }
}
