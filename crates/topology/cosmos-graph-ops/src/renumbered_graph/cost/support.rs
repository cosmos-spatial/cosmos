//! 所有真实支持记录完整成功后才投影；没有未知转零或非主导门槛省略。
use cosmos_graph_schema::{VertexKind as V,EdgeKind as E};
use cosmos_index::{u64_schema_support_costs,u8_bitmap_check_support_costs,permutation_read_support_costs};
use cosmos_memory::loan_control_costs;
use super::arithmetic::{size as s,sum,maximum};
pub(super) const fn quote()->Option<u64>{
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
        Some(vertices.check_domains),Some(vertices.to_new),Some(edges.check_domains),Some(edges.to_new),
        sum(&[(1,s::<&[u64]>()),(1,s::<usize>()),(1,s::<Option<&u64>>())]),
        sum(&[(1,s::<&[u8]>()),(1,s::<usize>()),(1,s::<Option<&u8>>())]),
        sum(&[(3,s::<usize>()),(1,s::<bool>())]),sum(&[(3,s::<u64>()),(1,s::<bool>())]),
        cosmos_foundation::checked_usize_to_u64_control_cost(),
        cosmos_memory::buffer_layout_allocation_bytes_control_cost::<u64>(),cosmos_memory::buffer_layout_allocation_bytes_control_cost::<u8>(),
        sum(&[(1,s::<&[u64]>()),(1,s::<usize>())]),sum(&[(1,s::<&[u8]>()),(1,s::<usize>())])])
}
