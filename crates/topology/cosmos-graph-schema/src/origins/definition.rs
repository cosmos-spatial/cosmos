use cosmos_index::RelationView;
use crate::{VertexKind,EdgeKind,OriginalSourceKind};
/// 真实图顶点域到固定原始域的完整有序来源行；仅持已检RelationView。
/// 四寿命独立借图域、R、offsets、targets，保留空行/重复/顺序及未引用R。
/// 无复制、默认、重绑或可写出口；初始关联不证明外部业务来源覆盖。
pub struct VertexOriginsView<'g,'r,'o,'a>{pub(super) relation:RelationView<'g,'r,'o,'a,VertexKind,OriginalSourceKind>}

/// 真实图边域到固定原始域的完整有序来源行；仅持已检RelationView。
/// 四寿命独立借图域、R、offsets、targets，保留空行/重复/顺序及未引用R。
/// 无复制、默认、重绑或可写出口；初始关联不证明外部业务来源覆盖。
pub struct EdgeOriginsView<'g,'r,'o,'a>{pub(super) relation:RelationView<'g,'r,'o,'a,EdgeKind,OriginalSourceKind>}
