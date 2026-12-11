use cosmos_foundation::{Error,Result};
use super::{check_frames as c,publish_frames as p,read_frames as d,arithmetic::{size,sum}};
pub(super) const fn query_frame(r:u64)->Option<u64>{sum(&[(2,size::<Error>()),(3,size::<Result<u64>>()),(r+2,size::<u64>()),(1,size::<Option<u64>>())])}
pub(super) const fn combine_frame(r:u64)->Option<u64>{sum(&[(r+3,size::<u64>()),(1,size::<bool>()),(1,size::<Option<u64>>()),(2,size::<Result<u64>>()),(2,size::<Error>())])}
pub(super) const fn check<K>()->Option<u64>{sum(&[(1,c::verify::<K>()),(1,c::keys::<K>()),(1,c::key_step::<K>()),(1,c::check::<K>()),(1,c::finish_check::<K>()),(1,c::handoff::<K>()),(1,c::drop_scratch()),(1,query_frame(2)),(1,combine_frame(2))])}
pub(super) const fn result<K>()->Option<u64>{sum(&[(1,p::prepare::<K>()),(1,p::finish::<K>()),(1,p::share::<K>()),(1,p::drop_checked::<K>()),(1,p::drop_prepared::<K>()),(1,p::drop_result::<K>()),(1,query_frame(1)),(1,combine_frame(1))])}
pub(super) const fn read<K>()->Option<u64>{sum(&[(1,d::reader::<K>()),(1,d::view::<K>()),(1,d::source_count::<K>()),(1,d::source_position::<K>()),(1,d::read_source::<K>()),(1,d::count::<K>()),(1,d::position::<K>()),(1,d::read::<K>()),(1,d::convert()),(1,d::index::<K>()),(1,d::clone_position::<K>()),(1,d::pointer()),(1,query_frame(2)),(1,combine_frame(2))])}
