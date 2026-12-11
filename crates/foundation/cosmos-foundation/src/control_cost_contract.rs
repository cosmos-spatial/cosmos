//! 独立 u128 完整类型参考与真实私有组合边界；不以生产报价生成 expected。

extern crate std;

use core::{mem::size_of,num::TryFromIntError,sync::atomic::{AtomicBool,Ordering}};
use crate::{CancellationState,CancellationToken,Error,ErrorCode};
use super::*;

fn s<T>() -> u128 { size_of::<T>() as u128 }

#[test]
fn token_creation_parents_and_strict_family_match_independent_u128() {
    let reference = s::<&CancellationState>();
    let option = s::<Option<&CancellationState>>();
    let token = s::<CancellationToken<'static>>();
    let from_state = reference + option + token;
    let empty = option + token;
    let creation = from_state.max(empty);
    for (name,actual,expected) in [
        ("token_from_state",token_from_state(),from_state),
        ("empty_token",empty_token(),empty),
        ("token_creation",cancellation_token_creation_control_cost(),creation),
    ] {
        assert_eq!(actual.map(u128::from),Some(expected),"独立取消形成父 {name}");
        std::println!("base_control.{name}={expected}");
    }
    std::println!("base_control.token_creation_layout: reference={reference} option={option} token={token}");
}

#[test]
fn independent_u128_all_base_leaves_conversion_children_and_ceil_match() {
    let error = s::<ErrorCode>() + s::<Error>();
    let load = s::<&AtomicBool>() + s::<Ordering>() + s::<bool>();
    let token = s::<CancellationToken<'_>>() + s::<Option<&CancellationState>>()
        + s::<&CancellationState>() + s::<bool>() + load;
    let from_u64 = s::<u64>() + s::<core::result::Result<usize,TryFromIntError>>();
    let ok_usize = s::<core::result::Result<usize,TryFromIntError>>() + s::<Option<usize>>();
    let to_usize = s::<u64>() + s::<core::result::Result<usize,TryFromIntError>>()
        + s::<Option<usize>>() + from_u64.max(ok_usize);
    let from_usize = s::<usize>() + s::<core::result::Result<u64,TryFromIntError>>();
    let ok_u64 = s::<core::result::Result<u64,TryFromIntError>>() + s::<Option<u64>>();
    let to_u64 = s::<usize>() + s::<core::result::Result<u64,TryFromIntError>>()
        + s::<Option<u64>>() + from_usize.max(ok_u64);
    let native = 2 * s::<u64>() + s::<Option<u64>>();
    let binary = 2 * s::<u64>() + s::<Option<u64>>() + native;
    let bool_to_u64 = s::<bool>() + s::<u64>();
    let ceil = 5 * s::<u64>() + 2 * s::<bool>() + s::<Option<u64>>() + bool_to_u64.max(native);
    for (name,actual,expected) in [
        ("error",error_new_control_cost(),error),("atomic_load",atomic_load(),load),
        ("token",cancellation_token_control_cost(),token),
        ("native_to_usize",native_to_usize(),from_u64),("result_ok_usize",result_ok_usize(),ok_usize),
        ("native_to_u64",native_to_u64(),from_usize),("result_ok_u64",result_ok_u64(),ok_u64),
        ("to_usize",checked_u64_to_usize_control_cost(),to_usize),
        ("to_u64",checked_usize_to_u64_control_cost(),to_u64),
        ("native_binary",native_u64_checked_binary_control_cost(),native),
        ("base_binary",checked_u64_binary_control_cost(),binary),
        ("ceil",checked_ceil_div_control_cost(),ceil),
    ] {
        assert_eq!(actual.map(u128::from),Some(expected),"独立基础控制节点 {name}");
        std::println!("base_control.{name}={expected}");
    }
}

#[test]
fn strict_frame_boundaries_and_ceil_failure_remain_independent_of_old_leaves() {
    assert_eq!(frame(&[(0,None)],&[]),None);
    assert_eq!(frame(&[(0,Some(u64::MAX))],&[]),Some(0));
    assert_eq!(frame(&[(2,Some(u64::MAX/2+1))],&[]),None);
    assert_eq!(frame(&[(1,Some(u64::MAX)),(1,Some(1))],&[]),None);
    assert_eq!(frame(&[(1,Some(u64::MAX))],&[Some(1)]),None);
    assert_eq!(frame(&[],&[Some(u64::MAX),None]),None);
    assert_eq!(frame(&[],&[None,Some(u64::MAX)]),None);
    assert_eq!(frame(&[(1,Some(u64::MAX-1))],&[Some(1)]),Some(u64::MAX));
    assert_eq!(frame(&[(u64::MAX,Some(1))],&[]),Some(u64::MAX));
    assert_eq!(super::ceil(None),None);
    assert_eq!(super::ceil(Some(u64::MAX)),None);
    for old in [error_new_control_cost(),cancellation_token_control_cost(),
        checked_usize_to_u64_control_cost(),checked_u64_to_usize_control_cost(),
        native_u64_checked_binary_control_cost(),checked_u64_binary_control_cost()] {
        assert!(old.is_some(),"ceil 私有输入失败不扩大六个旧叶的必需集合");
    }
}
