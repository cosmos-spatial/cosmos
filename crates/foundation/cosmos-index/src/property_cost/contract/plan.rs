use cosmos_foundation::{Error, Result};
use cosmos_memory::BufferLayout;
use crate::u64_cost::contract::Oracle;
use super::s;

pub(super) fn populate(o: &mut Oracle) {
    o.frame("property_slice_len",&[s::<&[u64]>()],&[],s::<usize>(),false,&[]);
    o.frame("property_size_of_u64",&[],&[],s::<usize>(),false,&[]);
    o.frame("property_native_sub",&[s::<u64>(),s::<u64>()],&[],s::<Option<u64>>(),false,&[]);
    o.frame("property_base_sub",&[s::<u64>(),s::<u64>()],&[],s::<Option<u64>>(),false,&["property_native_sub"]);
    o.frame("property_ok_or",&[s::<Option<u64>>(),s::<Error>()],&[s::<u64>()],s::<Result<u64>>(),true,&[]);
    o.frame("property_query",&[],&[s::<Option<u64>>(),s::<u64>()],s::<Result<u64>>(),true,&["error"]);
    o.frame("property_layout_size",&[s::<&core::alloc::Layout>()],&[],s::<usize>(),false,&[]);
    o.frame("property_bytes64",&[s::<&BufferLayout<u64>>()],&[s::<usize>()],s::<u64>(),false,&["property_layout_size"]);
    o.frame("property_bytes8",&[s::<&BufferLayout<u8>>()],&[s::<usize>()],s::<u64>(),false,&["property_layout_size"]);
}
