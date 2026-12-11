//! 完整来源先成功，再投影；非主导未知不被max遮盖，全部仅const执行。
use cosmos_graph_schema::{VertexKind as V,EdgeKind as E,DirectedRenumberingRequest};
use cosmos_index::{u64_schema_support_costs,u8_bitmap_check_support_costs,permutation_read_support_costs};
use cosmos_memory::loan_control_costs;
use super::arithmetic::{size as s,sum,maximum};
pub(super) const fn standard()->Option<u64>{maximum(&[
    sum(&[(1,s::<&[u64]>()),(1,s::<usize>()),(1,s::<Option<&u64>>())]),
    sum(&[(3,s::<usize>()),(1,s::<bool>())]),
    sum(&[(3,s::<u64>()),(1,s::<bool>())]),
    sum(&[(2,s::<*const DirectedRenumberingRequest<'_,'_>>()),(1,s::<bool>())]),
])}
pub(super) const fn checker()->Option<u64>{
    let schema=match u64_schema_support_costs::<V,E>(){Some(v)=>v,None=>return None};
    let bitmap=match u8_bitmap_check_support_costs(){Some(v)=>v,None=>return None};
    let wide=match loan_control_costs::<u64>(){Some(v)=>v,None=>return None};
    let narrow=match loan_control_costs::<u8>(){Some(v)=>v,None=>return None};
    let vertices=match permutation_read_support_costs::<V>(){Some(v)=>v,None=>return None};
    let edges=match permutation_read_support_costs::<E>(){Some(v)=>v,None=>return None};
    maximum(&[Some(schema.scalar),Some(schema.domain),Some(schema.layout),Some(schema.loan),Some(schema.two_buffer_cost_query),
        Some(bitmap.bytes),Some(bitmap.prepare),Some(bitmap.reset),Some(bitmap.mark),Some(bitmap.layout),Some(bitmap.two_buffer_cost_query),
        Some(wide.len),Some(wide.capacity),Some(wide.slice),Some(wide.append),Some(wide.truncate),Some(wide.mut_slice),Some(wide.fill),
        Some(narrow.len),Some(narrow.capacity),Some(narrow.slice),Some(narrow.append),Some(narrow.truncate),Some(narrow.mut_slice),Some(narrow.fill),
        Some(vertices.check_domains),Some(vertices.to_new),Some(edges.check_domains),Some(edges.to_new),standard()])
}
pub(super) const fn result()->Option<u64>{
    let schema=match u64_schema_support_costs::<V,E>(){Some(v)=>v,None=>return None};
    maximum(&[Some(schema.scalar),Some(schema.domain),Some(schema.two_buffer_cost_query),
        cosmos_runtime::shared_result_query_planning_control_cost(Some(schema.two_buffer_cost_query)),
        cosmos_memory::shared_control_layout_control_cost::<u64>(),standard()])
}
