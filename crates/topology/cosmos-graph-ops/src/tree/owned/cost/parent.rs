use cosmos_foundation::{Error, Result};
use super::{frames as f, arithmetic::{size,sum}};
pub(super) const fn query_frame() -> Option<u64> {
    sum(&[(2,size::<Error>()),(3,size::<Result<u64>>()),(7,size::<u64>()),(1,size::<Option<u64>>())])
}
pub(super) const fn combine_frame() -> Option<u64> {
    sum(&[(8,size::<u64>()),(1,size::<bool>()),(1,size::<Option<u64>>()),(2,size::<Result<u64>>()),(2,size::<Error>())])
}
/// 全部新父的受检和；参数、模式、目标与聚合各一份，实际旧子链另取峰值。
pub(super) const fn compute<K>() -> Option<u64> {
    sum(&[(1,f::plan()),(1,f::prepare::<K>()),(1,f::produce::<K>()),(1,f::copy::<K>()),(1,f::check::<K>()),(1,f::drop_frozen()),(1,f::drop_building()),(1,f::drop_checked::<K>()),(1,query_frame()),(1,combine_frame()),(1,f::prepare_planned::<K>()),(1,f::prepare_for_entry::<K>()),(1,f::prepare_checked::<K>()),(1,f::error_facts::<K>()),(1,f::failure_at::<K>()),(1,f::observe_at::<K>())])
}
