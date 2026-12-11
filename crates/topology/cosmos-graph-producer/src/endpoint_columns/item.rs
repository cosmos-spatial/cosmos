use cosmos_foundation::Result;
use cosmos_graph_schema::{DirectedGraphSource,VertexKind,EdgeKind};
use cosmos_index::{Domain,PermutationView};
use cosmos_memory::LoanBuffer;
use crate::checked::to_u64;

/// 单边先按 pE 读旧边，再按 qV 转换两端并在真实目标 V resolve。
/// 前件为已核四端与 index<count；两值取得后才写，首 append 成功/次
/// 失败保留真实不齐前缀，不代替上层推进。O(1)，精确整数，设施错误
/// 原样传播，无申请、取消点或共享写；位置及引用不逃逸本调用。
pub(super) fn item(old:&DirectedGraphSource<'_>,new_vertices:&Domain<VertexKind>,new_edges:&Domain<EdgeKind>,
    vertex_map:&PermutationView<'_,'_,'_,'_,VertexKind>,edge_map:&PermutationView<'_,'_,'_,'_,EdgeKind>,
    sources:&mut LoanBuffer<'_,u64>,targets:&mut LoanBuffer<'_,u64>,index:usize,
)->Result<()>{
    let converted=to_u64(index);let index64=converted?;
    let new_edge_result=new_edges.position(index64);let new_edge=new_edge_result?;
    let old_edge_result=edge_map.to_old(new_edge);let old_edge=old_edge_result?;
    let old_source_result=old.edge_source(old_edge);let old_source=old_source_result?;
    let new_source_result=vertex_map.to_new(old_source);let new_source=new_source_result?;
    let mut numeric=new_vertices.resolve(new_source);let source_index=numeric?;
    let old_target_result=old.edge_target(old_edge);let old_target=old_target_result?;
    let new_target_result=vertex_map.to_new(old_target);let new_target=new_target_result?;
    numeric=new_vertices.resolve(new_target);let target_index=numeric?;
    let mut operation=sources.append(source_index);operation?;
    operation=targets.append(target_index);operation?;Ok(())
}
