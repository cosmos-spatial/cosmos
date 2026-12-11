//! 本机u64安全切片接口的完整对象链；仅const展开，不声称机器栈。
use core::ops::{Range,RangeFrom};
use super::arithmetic::{size as s,sum,maximum};
type A=&'static [u64];
type U=usize;
type P=*const [u64];
type Ptr=*const u64;
/// 对应实际len、单元素get、Range及RangeFrom链；每个必需子项完整传播未知。
pub(super) const fn chains()->[Option<u64>;13]{
    let metadata_intr=sum(&[(1,s::<P>()),(1,s::<U>())]);
    let metadata=sum(&[(1,s::<P>()),(1,s::<U>()),(1,metadata_intr)]);
    let len=sum(&[(1,s::<A>()),(1,s::<P>()),(1,s::<U>()),(1,metadata)]);
    let get_intr=sum(&[(1,s::<A>()),(1,s::<U>()),(1,s::<&u64>())]);
    let index_get=sum(&[(2,s::<U>()),(1,s::<A>()),(1,s::<bool>()),(1,s::<&u64>()),(1,s::<Option<&u64>>()),(1,maximum(&[len,get_intr]))]);
    let slice_get=sum(&[(1,s::<A>()),(1,s::<U>()),(1,s::<Option<&u64>>()),(1,index_get)]);
    let unchecked_sub=sum(&[(3,s::<U>())]);
    let checked_sub=sum(&[(3,s::<U>()),(1,s::<bool>()),(1,s::<Option<U>>()),(1,unchecked_sub)]);
    let offset=sum(&[(2,s::<Ptr>()),(1,s::<U>())]);
    let aggregate=sum(&[(1,s::<Ptr>()),(1,s::<U>()),(1,s::<P>())]);
    let offset_len=sum(&[(2,s::<P>()),(2,s::<U>()),(2,s::<Ptr>()),(1,maximum(&[offset,aggregate]))]);
    let range_get=sum(&[(1,s::<Range<U>>()),(2,s::<A>()),(1,s::<Option<U>>()),(2,s::<U>()),(2,s::<bool>()),(2,s::<P>()),(1,s::<Option<A>>()),(1,maximum(&[checked_sub,len,offset_len]))]);
    let slice_range=sum(&[(1,s::<A>()),(1,s::<Range<U>>()),(1,s::<Option<A>>()),(1,range_get)]);
    let from_get=sum(&[(1,s::<RangeFrom<U>>()),(2,s::<A>()),(1,s::<U>()),(1,s::<Range<U>>()),(1,s::<Option<A>>()),(1,maximum(&[len,range_get]))]);
    let slice_from=sum(&[(1,s::<A>()),(1,s::<RangeFrom<U>>()),(1,s::<Option<A>>()),(1,from_get)]);
    [metadata_intr,metadata,len,get_intr,index_get,slice_get,checked_sub,offset,aggregate,offset_len,range_get,slice_range,slice_from]
}
pub(super) const fn quote()->Option<u64>{maximum(&chains())}
