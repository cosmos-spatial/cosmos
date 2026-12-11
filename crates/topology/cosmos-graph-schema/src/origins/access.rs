use cosmos_foundation::Result;
use cosmos_index::Position;
use crate::{VertexKind,EdgeKind,OriginalSourceKind};
use super::{VertexOriginsView,EdgeOriginsView};
impl<'r> VertexOriginsView<'_,'r,'_,'_>{
    /// 实际实体行数，O(1)，不解除域身份。
    pub fn len(&self)->u64{let relation=&self.relation;relation.len()}
    /// 真实全部出现数，重复计入；受检换算失败为容量错误，O(1)/无申请。
    pub fn total_target_count(&self)->Result<u64>{let relation=&self.relation;relation.total_target_count()}
    /// 核实际源位置后读有序行长，空行0；错域ContractMismatch，其余原样。
    /// O(1)/O(1)，精确整数，无申请或共享写。
    pub fn target_count(&self,position:Position<'_,VertexKind>)->Result<u64>{let relation=&self.relation;relation.target_count(position)}
    /// 按行内出现号读取typed原始位置；错域ContractMismatch、越界IIV。
    /// 返回位置仅借R，不继续保有本行第k次出现资格；O(1)/O(1)，只读。
    pub fn target_at(&self,position:Position<'_,VertexKind>,occurrence:u64)->Result<Position<'r,OriginalSourceKind>>{let relation=&self.relation;relation.target_at(position,occurrence)}
}

impl<'r> EdgeOriginsView<'_,'r,'_,'_>{
    /// 实际实体行数，O(1)，不解除域身份。
    pub fn len(&self)->u64{let relation=&self.relation;relation.len()}
    /// 真实全部出现数，重复计入；受检换算失败为容量错误，O(1)/无申请。
    pub fn total_target_count(&self)->Result<u64>{let relation=&self.relation;relation.total_target_count()}
    /// 核实际源位置后读有序行长，空行0；错域ContractMismatch，其余原样。
    /// O(1)/O(1)，精确整数，无申请或共享写。
    pub fn target_count(&self,position:Position<'_,EdgeKind>)->Result<u64>{let relation=&self.relation;relation.target_count(position)}
    /// 按行内出现号读取typed原始位置；错域ContractMismatch、越界IIV。
    /// 返回位置仅借R，不继续保有本行第k次出现资格；O(1)/O(1)，只读。
    pub fn target_at(&self,position:Position<'_,EdgeKind>,occurrence:u64)->Result<Position<'r,OriginalSourceKind>>{let relation=&self.relation;relation.target_at(position,occurrence)}
}
