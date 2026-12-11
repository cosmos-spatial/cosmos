//! 独立u128逐槽参考；期望值不调用生产帧或其聚合生成。

extern crate std;

use core::mem::size_of;
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_foundation::checked::checked_add;
use cosmos_index::{U64KeySource, u64_index_control_cost};
use cosmos_memory::BufferLayout;
use crate::{SourceTreeLayout as L, SourceTreeCandidateView as V,
    directed_topology_schema_control_cost, source_tree_schema_control_cost};
use super::{frames as h, arithmetic::sum, parent::complete_parent};

enum Kind {}
type Src = U64KeySource<'static, Kind>;
type View = V<'static, 'static, 'static, Kind>;
type X = BufferLayout<u64>;
fn s<T>() -> u128 { size_of::<T>() as u128 }

#[test]
fn independent_u128_twelve_complete_frames_and_real_child_queries() {
    let layout_numbers = s::<u64>() + s::<u64>() + s::<bool>() + s::<u64>()
        + s::<Result<u64>>() + s::<Result<u64>>() + s::<u64>();
    let layout_request = s::<Result<X>>() + s::<X>() + s::<Result<usize>>() + s::<usize>();
    let layout_new = layout_numbers + layout_request + s::<L>() + s::<Error>() + s::<Result<L>>();
    let node_count = s::<&L>() + s::<usize>();
    let element_count = s::<&L>() + s::<usize>();
    let allocation = s::<&L>() + s::<X>();
    let view_parameters = s::<&Src>() + s::<&[u64]>() + s::<CancellationToken<'_>>();
    let view_shape = s::<Result<()>>() + s::<u64>() + s::<Result<L>>() + s::<L>()
        + s::<&L>() + s::<usize>() + s::<usize>() + s::<bool>();
    let view_new = view_parameters + view_shape + s::<View>() + s::<Error>() + s::<Result<View>>();
    let view_count = s::<&View>() + s::<usize>();
    let pointers = s::<*const Src>() + s::<*const Src>();
    let check = s::<&View>() + s::<&Src>() + pointers + s::<bool>() + s::<Error>() + s::<Result<()>>();
    let ptr_eq = pointers + s::<bool>();
    let read_parameters = s::<&View>() + s::<usize>() + s::<usize>();
    let read_locals = s::<&L>() + s::<usize>() + s::<bool>() + s::<usize>() + s::<&[u64]>();
    let read = read_parameters + read_locals + s::<Error>() + s::<Result<u64>>();
    let left = s::<&View>() + s::<usize>() + s::<usize>() + s::<Result<u64>>();
    let right = s::<&View>() + s::<usize>() + s::<usize>() + s::<Result<u64>>();
    let query_values = s::<Result<u64>>() + s::<Option<u64>>() + 4*s::<u64>() + s::<bool>();
    let query = query_values + 2*s::<Error>() + s::<Result<u64>>();
    let expected = [layout_new,node_count,element_count,allocation,view_new,view_count,check,ptr_eq,read,left,right,query];
    let actual = [h::layout_new(),h::layout_node_count(),h::layout_element_count(),h::layout_allocation(),
        h::view_new::<Kind>(),h::view_node_count::<Kind>(),h::check_source::<Kind>(),h::ptr_eq::<Kind>(),
        h::read_column::<Kind>(),h::left_or_source_value::<Kind>(),h::right_value::<Kind>(),h::query()];
    for (index,(actual,expected)) in actual.into_iter().zip(expected).enumerate() {
        assert_eq!(u128::from(actual.unwrap()),expected,"完整新H[{index}]");
    }
    let parent: u128 = expected.into_iter().sum();
    assert_eq!(u128::from(complete_parent::<Kind>().unwrap()),parent);
    let e05 = u64_index_control_cost::<Kind>().unwrap();
    let g = directed_topology_schema_control_cost().unwrap();
    let child = u128::from(e05).max(u128::from(g));
    assert_eq!(u128::from(source_tree_schema_control_cost::<Kind>().unwrap()),parent+child);
    std::println!("07A新H={expected:?}; A07A={parent}; C05={e05}; G06A={g}; C07A={}",parent+child);
}

#[test]
fn actual_parent_sum_rejects_unknown_zero_times_unknown_and_overflow() {
    let complete = [(1,h::layout_new()),(1,h::layout_node_count()),(1,h::layout_element_count()),
        (1,h::layout_allocation()),(1,h::view_new::<Kind>()),(1,h::view_node_count::<Kind>()),
        (1,h::check_source::<Kind>()),(1,h::ptr_eq::<Kind>()),(1,h::read_column::<Kind>()),
        (1,h::left_or_source_value::<Kind>()),(1,h::right_value::<Kind>()),(1,h::query())];
    assert_eq!(sum(&complete),complete_parent::<Kind>());
    let mut unknown = complete;
    unknown[1].1 = None;
    assert_eq!(sum(&unknown),None,"非主导的新帧未知也拒绝完整父和");
    assert_eq!(sum(&[(0,None)]),None);
    assert_eq!(sum(&[(2,Some(u64::MAX))]),None);
    assert_eq!(sum(&[(1,Some(u64::MAX)),(1,Some(1))]),None);
    assert_eq!(sum(&[(1,Some(u64::MAX)),(1,Some(0))]),Some(u64::MAX));
    let size_error = Error::new(ErrorCode::RepresentationCapacityExceeded);
    assert_eq!(checked_add(u64::MAX,1).ok_or(size_error),Err(size_error),"查询同一最终受检加法拒绝溢出");
    assert_eq!(checked_add(u64::MAX,0).ok_or(size_error),Ok(u64::MAX));
}
