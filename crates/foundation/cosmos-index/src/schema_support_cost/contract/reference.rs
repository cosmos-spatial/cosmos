//! 独立u128参考按实际参数、局部、完整返回及子链建图，不调用生产成本公式。

use cosmos_foundation::Result;
use cosmos_memory::{BufferElement,BufferLayout};
use crate::{Domain, Position};
use crate::u64_cost::contract::Oracle;
use super::s;

pub(super) fn domain<K>(o: &mut Oracle) -> [u128; 4] {
    o.frame("support_domain_new",&[s::<u64>()],&[],s::<Domain<K>>(),false,&[]);
    o.frame("support_domain_len",&[s::<&Domain<K>>()],&[],s::<u64>(),false,&[]);
    o.frame("support_position_new",&[s::<&Domain<K>>(),s::<u64>()],&[],s::<Position<'_,K>>(),false,&[]);
    o.frame("support_domain_position",&[s::<&Domain<K>>(),s::<u64>()],&[s::<bool>()],
        s::<Result<Position<'_,K>>>(),true,&["support_position_new","error"]);
    o.frame("support_position_source",&[s::<Position<'_,K>>()],&[],s::<&Domain<K>>(),false,&[]);
    o.frame("support_position_index",&[s::<Position<'_,K>>()],&[],s::<u64>(),false,&[]);
    o.frame("support_ptr_eq",&[s::<*const Domain<K>>(),s::<*const Domain<K>>()],&[],s::<bool>(),false,&[]);
    o.frame("support_domain_resolve",&[s::<&Domain<K>>(),s::<Position<'_,K>>()],
        &[s::<&Domain<K>>(),s::<u64>(),s::<bool>(),s::<bool>()],s::<Result<u64>>(),true,
        &["support_position_source","support_position_index","support_ptr_eq","error"]);
    [o.get("support_domain_new"),o.get("support_domain_len"),
        o.get("support_domain_position"),o.get("support_domain_resolve")]
}

pub(crate) fn planning(o: &mut Oracle) {
    o.frame("support_slice_len",&[s::<&[u64]>()],&[],s::<usize>(),false,&[]);
    o.frame("support_size_of_u64",&[],&[],s::<usize>(),false,&[]);
    o.frame("support_native_sub",&[s::<u64>(),s::<u64>()],&[],s::<Option<u64>>(),false,&[]);
    o.frame("support_base_sub",&[s::<u64>(),s::<u64>()],&[],s::<Option<u64>>(),false,&["support_native_sub"]);
    o.frame("support_ok_or",&[s::<Option<u64>>(),s::<cosmos_foundation::Error>()],&[s::<u64>()],s::<Result<u64>>(),true,&[]);
    o.frame("support_property_query",&[],&[s::<Option<u64>>(),s::<u64>()],s::<Result<u64>>(),true,&["error"]);
    layout_queries::<u64>(o);

    o.frame("support_capacity_error",&[],&[],s::<cosmos_foundation::Error>(),false,&["error"]);
    o.frame("support_ok_or_else",&[s::<Option<u64>>()],&[],s::<Result<u64>>(),true,&["support_capacity_error"]);
    o.frame("support_old_size",&[],&[s::<usize>(),s::<Option<u64>>()],s::<Result<u64>>(),true,
        &["support_size_of_u64","base_to_u64","support_ok_or_else"]);
    o.frame("support_old_add",&[s::<u64>(),s::<u64>()],&[s::<Option<u64>>()],s::<Result<u64>>(),true,&["base_add","support_ok_or_else"]);
    o.frame("support_old_times",&[s::<u64>(),s::<u64>()],&[s::<Option<u64>>()],s::<Result<u64>>(),true,&["base_mul","support_ok_or_else"]);
    o.frame("support_allocation_control_size",&[],&[],s::<usize>(),false,&["support_size_of_u64"]);
    o.frame("support_two_buffer_query",&[],&[17*s::<u64>(),4*s::<u64>(),s::<Result<u64>>()],s::<Result<u64>>(),true,
        &["support_old_size","support_old_add","support_old_times","support_allocation_control_size"]);
}

/// 同一独立表达式按真实T实例化；旧u64与新u8消费者不依赖布局恰相等。
pub(crate) fn layout_queries<T: BufferElement>(o: &mut Oracle) {
    o.frame("support_layout_size",&[s::<&core::alloc::Layout>()],&[],s::<usize>(),false,&[]);
    o.frame("support_layout_element_size",&[],&[],s::<usize>(),false,&[]);
    o.frame("support_layout_capacity",&[s::<&BufferLayout<T>>()],&[s::<usize>(),s::<usize>()],s::<usize>(),false,
        &["support_layout_size","support_layout_element_size"]);
    o.frame("support_allocation_bytes",&[s::<&BufferLayout<T>>()],&[s::<usize>()],s::<u64>(),false,&["support_layout_size"]);
}
