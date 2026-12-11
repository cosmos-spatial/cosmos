//! 独立u128逐槽参考；期望不调用生产帧或生产聚合器生成。

extern crate std;

use core::mem::size_of;
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result, checked::checked_add};
use cosmos_index::{Domain, Position};
use crate::{DirectedGraphSource, VertexKind, VertexU64PropertyView, PartialVertexU64PropertyView,
    directed_topology_schema_control_cost, vertex_u64_property_control_cost};
use super::{frames as h, arithmetic::sum, parent::complete_parent};

type Src = DirectedGraphSource<'static>;
type D = Domain<VertexKind>;
type VP = Position<'static, VertexKind>;
type Full = VertexU64PropertyView<'static, 'static, 'static>;
type Partial = PartialVertexU64PropertyView<'static, 'static, 'static, 'static>;
fn s<T>() -> u128 { size_of::<T>() as u128 }

#[test]
fn independent_u128_fourteen_complete_frames_and_real_g_query() {
    let full_parameters = s::<&Src>() + s::<&[u64]>() + s::<CancellationToken<'_>>();
    let full_shape = s::<Result<()>>() + s::<&D>() + s::<u64>() + s::<Result<usize>>()
        + s::<usize>() + s::<usize>() + s::<bool>();
    let full_construct = full_parameters + full_shape + s::<Full>() + s::<Error>() + s::<Result<Full>>();
    let partial_parameters = s::<&Src>() + s::<&[u8]>() + s::<&[u64]>() + s::<CancellationToken<'_>>();
    let partial_shape = s::<Result<()>>() + s::<&D>() + s::<u64>() + s::<Result<usize>>()
        + 4*s::<usize>() + 2*s::<bool>() + s::<Result<bool>>();
    let partial_construct = partial_parameters + partial_shape + s::<Partial>() + s::<Error>() + s::<Result<Partial>>();
    let step_parameters = s::<&[u8]>() + s::<&mut usize>() + s::<CancellationToken<'_>>();
    let step_locals = s::<Result<()>>() + 5*s::<usize>() + 4*s::<bool>() + s::<Result<u8>>() + s::<u8>();
    let step = step_parameters + step_locals + s::<Error>() + s::<Result<bool>>();
    let read_marker = s::<&[u8]>() + s::<usize>() + s::<Option<&u8>>() + s::<&u8>()
        + s::<u8>() + s::<Error>() + s::<Result<u8>>();
    let len8 = s::<&[u8]>() + s::<usize>();
    let get8 = s::<&[u8]>() + s::<usize>() + s::<Option<&u8>>();
    let pair_parameters = s::<&Src>() + s::<&Src>();
    let pair_locals = s::<&D>() + s::<&D>() + s::<*const D>() + s::<*const D>() + s::<bool>();
    let pair = pair_parameters + pair_locals + s::<Error>() + s::<Result<()>>();
    let full_check = s::<&Full>() + s::<&Src>() + s::<&Src>() + s::<Result<()>>();
    let partial_check = s::<&Partial>() + s::<&Src>() + s::<&Src>() + s::<Result<()>>();
    let full_len = s::<&Full>() + s::<&Src>() + s::<&D>() + s::<u64>();
    let partial_len = s::<&Partial>() + s::<&Src>() + s::<&D>() + s::<u64>();
    let full_read_parameters = s::<&Full>() + s::<VP>();
    let full_read_locals = s::<&Src>() + s::<&D>() + s::<Result<u64>>() + s::<u64>()
        + s::<Result<usize>>() + s::<usize>();
    let full_read = full_read_parameters + full_read_locals + s::<Error>() + s::<Result<u64>>();
    let partial_read_parameters = s::<&Partial>() + s::<VP>();
    let partial_read_locals = s::<&Src>() + s::<&D>() + s::<Result<u64>>() + s::<u64>()
        + s::<Result<usize>>() + s::<usize>() + s::<Result<u8>>() + s::<u8>()
        + s::<Option<u64>>() + s::<Result<u64>>() + s::<u64>();
    let partial_read = partial_read_parameters + partial_read_locals + s::<Error>() + s::<Result<Option<u64>>>();
    let query = s::<Error>() + s::<Result<u64>>() + s::<u64>() + s::<Option<u64>>()
        + s::<u64>() + s::<Error>() + s::<Result<u64>>();
    let expected = [full_construct,partial_construct,step,read_marker,len8,get8,pair,full_check,
        partial_check,full_len,partial_len,full_read,partial_read,query];
    let actual = [h::full_construct(),h::partial_construct(),h::presence_step(),h::presence_read(),
        h::u8_len(),h::u8_get(),h::source_pair(),h::full_check_source(),h::partial_check_source(),
        h::full_len(),h::partial_len(),h::full_read(),h::partial_read(),h::query()];
    for (index,(actual,expected)) in actual.into_iter().zip(expected).enumerate() {
        assert_eq!(u128::from(actual.unwrap()), expected, "完整生产H[{index}]");
    }
    let parent: u128 = expected.into_iter().sum();
    let g = directed_topology_schema_control_cost().unwrap();
    assert_eq!(u128::from(complete_parent().unwrap()), parent);
    assert_eq!(u128::from(vertex_u64_property_control_cost().unwrap()), parent + u128::from(g));
    std::println!("09A生产H={expected:?}; A14={parent}; G={g}; C_property={}",parent + u128::from(g));
}

#[test]
fn strict_parent_unknown_zero_times_unknown_and_checked_overflow() {
    let complete = [(1,h::full_construct()),(1,h::partial_construct()),(1,h::presence_step()),
        (1,h::presence_read()),(1,h::u8_len()),(1,h::u8_get()),(1,h::source_pair()),
        (1,h::full_check_source()),(1,h::partial_check_source()),(1,h::full_len()),
        (1,h::partial_len()),(1,h::full_read()),(1,h::partial_read()),(1,h::query())];
    assert_eq!(sum(&complete), complete_parent());
    let mut unknown = complete;
    unknown[4].1 = None;
    assert_eq!(sum(&unknown), None, "非主导u8长度帧未知也必须传播");
    assert_eq!(sum(&[(0,None)]), None);
    assert_eq!(sum(&[(2,Some(u64::MAX))]), None);
    assert_eq!(sum(&[(1,Some(u64::MAX)),(1,Some(1))]), None);
    assert_eq!(sum(&[(1,Some(u64::MAX)),(1,Some(0))]), Some(u64::MAX));
    let size_error = Error::new(ErrorCode::RepresentationCapacityExceeded);
    assert_eq!(checked_add(u64::MAX,1).ok_or(size_error), Err(size_error));
    assert_eq!(checked_add(u64::MAX,0).ok_or(size_error), Ok(u64::MAX));
}
