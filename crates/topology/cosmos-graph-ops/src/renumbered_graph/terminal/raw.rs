//! 本次指定输入的只读传递聚合；不缓存长度、身份、认证或资源权限。
pub(super) struct RawGraphInputs<'a>{
 pub n:u64,pub r:u64,
 pub sources:&'a[u64],pub targets:&'a[u64],pub p_v:&'a[u64],pub p_e:&'a[u64],
 pub vertex_full:&'a[u64],pub vertex_present:&'a[u8],pub vertex_partial:&'a[u64],
 pub edge_full:&'a[u64],pub edge_present:&'a[u8],pub edge_partial:&'a[u64],
 pub vertex_origin_offsets:&'a[u64],pub vertex_origin_targets:&'a[u64],pub edge_origin_offsets:&'a[u64],pub edge_origin_targets:&'a[u64],
 pub edge_vertex_targets:&'a[u64],pub vertex_edge_present:&'a[u8],pub vertex_edge_targets:&'a[u64],
}
