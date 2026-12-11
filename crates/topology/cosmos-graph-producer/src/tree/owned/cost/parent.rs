use cosmos_foundation::{Error, Result};
use super::{frames as f, arithmetic::{size,sum}};
pub(super) const fn query_frame() -> Option<u64> {
    sum(&[(2,size::<Error>()),(3,size::<Result<u64>>()),(4,size::<u64>()),(1,size::<Option<u64>>())])
}
pub(super) const fn combine_frame() -> Option<u64> {
    sum(&[(5,size::<u64>()),(1,size::<bool>()),(1,size::<Option<u64>>()),(2,size::<Result<u64>>()),(2,size::<Error>())])
}
/// 全部新父的受检和；参数、模式、目标与聚合各一份，实际旧子链另取峰值。
pub(super) const fn compute<K>() -> Option<u64> {
    sum(&[(1,f::build::<K>()),(1,f::emit_loop::<K>()),(1,f::emit_step::<K>()),(1,f::word::<K>()),(1,query_frame()),(1,combine_frame())])
}
