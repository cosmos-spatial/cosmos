use cosmos_foundation::{CancellationToken,Result};
use cosmos_index::{Domain,check_relation_structure};
use crate::{DirectedGraphSource,OriginalSourceKind};
use super::{VertexOriginsView,EdgeOriginsView};
impl<'g,'r,'o,'a> VertexOriginsView<'g,'r,'o,'a>{
    /// 从实际最终Source取域，完整检查全部CSR结构后才建立来源视图。
    /// offsets须恰为域长+1、首0/末L/单调且targets均在R；保持原顺序和重复。
    /// 取消/结构拒绝/容量错误原样传播；空R允许所有行为空。时间O(N+L)、
    /// 控制空间O(1)，N为实体数、L为出现数；无申请/unsafe/回调/共享写。
    /// 四输入借用分别保活，不签发业务完整性、迁移或拥有发布资格。
    pub fn from_source<'i>(source:&'g DirectedGraphSource<'i>,originals:&'r Domain<OriginalSourceKind>,offsets:&'o [u64],targets:&'a [u64],cancel:CancellationToken<'_>)->Result<Self>{
        let actual=source.vertex_domain();
        let checked=check_relation_structure(actual,originals,offsets,targets,cancel);
        let relation=checked?;
        let assembled=Self{relation};
        Ok(assembled)
    }
}

impl<'g,'r,'o,'a> EdgeOriginsView<'g,'r,'o,'a>{
    /// 从实际最终Source取域，完整检查全部CSR结构后才建立来源视图。
    /// offsets须恰为域长+1、首0/末L/单调且targets均在R；保持原顺序和重复。
    /// 取消/结构拒绝/容量错误原样传播；空R允许所有行为空。时间O(N+L)、
    /// 控制空间O(1)，N为实体数、L为出现数；无申请/unsafe/回调/共享写。
    /// 四输入借用分别保活，不签发业务完整性、迁移或拥有发布资格。
    pub fn from_source<'i>(source:&'g DirectedGraphSource<'i>,originals:&'r Domain<OriginalSourceKind>,offsets:&'o [u64],targets:&'a [u64],cancel:CancellationToken<'_>)->Result<Self>{
        let actual=source.edge_domain();
        let checked=check_relation_structure(actual,originals,offsets,targets,cancel);
        let relation=checked?;
        let assembled=Self{relation};
        Ok(assembled)
    }
}
