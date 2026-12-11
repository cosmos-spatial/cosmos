use cosmos_foundation::{Error, Result};
use super::{frames as f, arithmetic::{size,sum}};
pub(super) const fn query_frame() -> Option<u64> {
    sum(&[(2,size::<Error>()),(3,size::<Result<u64>>()),(3,size::<u64>()),(1,size::<Option<u64>>())])
}
pub(super) const fn combine_frame() -> Option<u64> {
    sum(&[(4,size::<u64>()),(1,size::<bool>()),(1,size::<Option<u64>>()),(2,size::<Result<u64>>()),(2,size::<Error>())])
}
/// 全部新父的受检和；参数、模式、目标与聚合各一份，实际旧子链另取峰值。
pub(super) const fn compute<K>() -> Option<u64> {
    sum(&[(1,f::layout_new()),(1,f::read_header()),(1,f::decode()),(1,f::view_new::<K>()),(1,f::check_source::<K>()),(1,f::key_value::<K>()),(1,f::tree_view::<K>()),(1,f::tree_start()),(1,f::element_count()),(1,f::allocation()),(1,f::pointer::<K>()),(1,query_frame()),(1,combine_frame())])
}
