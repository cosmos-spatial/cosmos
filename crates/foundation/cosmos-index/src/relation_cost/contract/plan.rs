use cosmos_foundation::{Error, Result};
use cosmos_memory::BufferLayout;
use crate::u64_cost::contract::Oracle;
use super::s;

pub(super) fn populate(o: &mut Oracle) {
    o.frame("relation_size_of_u64",&[],&[],s::<usize>(),false,&[]);
    o.frame("relation_native_sub",&[s::<u64>(),s::<u64>()],&[],s::<Option<u64>>(),false,&[]);
    o.frame("relation_base_sub",&[s::<u64>(),s::<u64>()],&[],s::<Option<u64>>(),false,&["relation_native_sub"]);
    o.frame("relation_ok_or",&[s::<Option<u64>>(),s::<Error>()],&[s::<u64>()],s::<Result<u64>>(),true,&[]);
    o.frame("relation_query",&[],&[s::<Option<u64>>(),s::<u64>()],s::<Result<u64>>(),true,&["error"]);
    o.frame("relation_native_layout_size",&[s::<&core::alloc::Layout>()],&[],s::<usize>(),false,&[]);
    o.frame("relation_allocation_query",&[s::<&BufferLayout<u64>>()],&[s::<usize>()],s::<u64>(),false,&["relation_native_layout_size"]);
}
