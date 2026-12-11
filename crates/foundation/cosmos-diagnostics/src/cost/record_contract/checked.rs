//! 独立标准u8/旧Backend链算术与严格来源验证；只用于测试。

use core::{mem::size_of, ffi::{c_int,c_uint,c_void}};
use std::collections::BTreeMap;
use crate::{StderrOutcome, ucrt::{api::Ucrt, ffi::UcrtFile, locked::LockedFile}};
type U = usize;
type S = &'static [u8];
type M = &'static mut [u8];
type P = *const [u8];
type p = *const u8;
fn n<X>() -> u128 { size_of::<X>() as u128 }

pub(super) fn standard_nodes() -> BTreeMap<&'static str,u128> {
    let mut v = BTreeMap::new();
    let len = n::<S>() + 3 * n::<P>() + 3 * n::<U>();
    v.insert("std:len", len);
    let held = n::<S>() + n::<U>() + n::<&u8>();
    let peak = [0].into_iter().max().unwrap();
    v.insert("std:get_intrinsic", held + peak);
    let held = 2 * n::<U>() + n::<S>() + n::<bool>() + n::<&u8>() + n::<Option<&u8>>();
    let peak = [len, v["std:get_intrinsic"]].into_iter().max().unwrap();
    v.insert("std:get_index_body", held + peak);
    let held = n::<S>() + n::<U>() + n::<Option<&u8>>();
    let peak = [v["std:get_index_body"]].into_iter().max().unwrap();
    v.insert("std:get_index", held + peak);
    let held = n::<M>() + n::<U>() + n::<&mut u8>();
    let peak = [0].into_iter().max().unwrap();
    v.insert("std:get_mut_intrinsic", held + peak);
    let held = 2 * n::<U>() + n::<M>() + n::<S>() + n::<bool>() + n::<&mut u8>() + n::<Option<&mut u8>>();
    let peak = [len, v["std:get_mut_intrinsic"]].into_iter().max().unwrap();
    v.insert("std:get_mut_body", held + peak);
    let held = n::<M>() + n::<U>() + n::<Option<&mut u8>>();
    let peak = [v["std:get_mut_body"]].into_iter().max().unwrap();
    v.insert("std:get_mut", held + peak);
    let held = 2 * n::<U>() + n::<(U,bool)>();
    let peak = [0].into_iter().max().unwrap();
    v.insert("std:add_intrinsic", held + peak);
    let held = 3 * n::<U>();
    let peak = [0].into_iter().max().unwrap();
    v.insert("std:unchecked", held + peak);
    let held = 2 * n::<bool>();
    let peak = [n::<()>()].into_iter().max().unwrap();
    v.insert("std:unlikely", held + peak);
    let held = 3 * n::<U>() + n::<(U,bool)>() + 2 * n::<bool>() + n::<Option<U>>();
    let peak = [v["std:add_intrinsic"], v["std:unlikely"], v["std:unchecked"]].into_iter().max().unwrap();
    v.insert("std:checked_add", held + peak);
    let held = 3 * n::<U>() + n::<bool>() + n::<Option<U>>();
    let peak = [v["std:unchecked"]].into_iter().max().unwrap();
    v.insert("std:checked_sub", held + peak);
    let held = 2 * n::<p>() + n::<U>();
    let peak = [0].into_iter().max().unwrap();
    v.insert("std:offset", held + peak);
    let held = n::<p>() + n::<U>() + n::<P>();
    let peak = [0].into_iter().max().unwrap();
    v.insert("std:aggregate", held + peak);
    let held = 2 * n::<P>() + 2 * n::<U>() + 2 * n::<p>();
    let peak = [v["std:offset"], v["std:aggregate"]].into_iter().max().unwrap();
    v.insert("std:offset_len", held + peak);
    let held = n::<core::ops::Range<U>>() + 2 * n::<S>() + n::<Option<U>>() + 2 * n::<U>() + 2 * n::<bool>() + 2 * n::<P>() + n::<Option<S>>();
    let peak = [v["std:checked_sub"], len, v["std:offset_len"]].into_iter().max().unwrap();
    v.insert("std:range_get_body", held + peak);
    let held = n::<S>() + n::<core::ops::Range<U>>() + n::<Option<S>>();
    let peak = [v["std:range_get_body"]].into_iter().max().unwrap();
    v.insert("std:range_get", held + peak);
    let held = n::<core::ops::RangeTo<U>>() + n::<S>() + n::<core::ops::Range<U>>() + n::<Option<S>>();
    let peak = [v["std:range_get_body"]].into_iter().max().unwrap();
    v.insert("std:range_to_get_body", held + peak);
    let held = n::<S>() + n::<core::ops::RangeTo<U>>() + n::<Option<S>>();
    let peak = [v["std:range_to_get_body"]].into_iter().max().unwrap();
    v.insert("std:range_to_get", held + peak);
    let held = n::<core::ops::Range<U>>() + 3 * n::<S>() + n::<Option<U>>() + 2 * n::<U>() + 2 * n::<bool>() + 2 * n::<P>();
    let peak = [v["std:checked_sub"], len, v["std:offset_len"]].into_iter().max().unwrap();
    v.insert("std:range_index_body", held + peak);
    let held = n::<core::ops::RangeTo<U>>() + 2 * n::<S>() + n::<core::ops::Range<U>>();
    let peak = [v["std:range_index_body"]].into_iter().max().unwrap();
    v.insert("std:range_to_index_body", held + peak);
    let held = 2 * n::<S>() + n::<core::ops::RangeTo<U>>();
    let peak = [v["std:range_to_index_body"]].into_iter().max().unwrap();
    v.insert("std:range_to_index", held + peak);
    v
}

/// 旧worker的H、八准确ABI、适配/guard及标准链单独重算，未用生产费用。
pub(super) fn backend_worker() -> u128 {
    let abi = [
        n::<c_int>(), n::<*mut c_int>() + n::<c_int>(), 2 * n::<c_int>(),
        n::<c_uint>() + n::<*mut UcrtFile>(), n::<*mut UcrtFile>() + n::<()>(),
        n::<*const c_void>() + 3 * n::<U>() + n::<*mut UcrtFile>(),
        n::<*mut UcrtFile>() + n::<c_int>(), n::<*mut UcrtFile>() + n::<()>(),
    ];
    let adapter = abi.map(|value| n::<&mut Ucrt>() + 2 * value);
    let worker = n::<S>() + n::<&mut Ucrt>() + n::<U>() + 4 * n::<c_int>() + 5 * n::<bool>()
        + n::<*mut c_int>() + n::<*mut UcrtFile>() + n::<*const u8>() + n::<*const c_void>()
        + n::<LockedFile<'_,Ucrt>>() + n::<&mut LockedFile<'_,Ucrt>>() + 2 * n::<StderrOutcome>();
    let acquire = n::<&mut Ucrt>() + n::<*mut UcrtFile>() + 2 * n::<LockedFile<'_,Ucrt>>() + adapter[4];
    let emit = n::<&mut LockedFile<'_,Ucrt>>() + n::<*const c_void>() + 2 * n::<U>()
        + n::<&mut Ucrt>() + n::<*mut UcrtFile>() + n::<c_int>() + 2 * n::<bool>()
        + n::<StderrOutcome>() + adapter[5].max(adapter[6]);
    let drop = n::<&mut LockedFile<'_,Ucrt>>() + n::<&mut Ucrt>() + n::<*mut UcrtFile>() + n::<()>() + adapter[7];
    let address = n::<*const u8>() + n::<*const ()>() + n::<U>()
        + (n::<*const u8>() + n::<*const ()>()).max(n::<*const ()>() + n::<U>());
    let arm = n::<*const u8>() + n::<U>() + n::<bool>() + address;
    let select = n::<(*const u8,)>() + 2 * n::<()>() + n::<bool>() + arm;
    let null = n::<*const UcrtFile>() + n::<*const u8>() + n::<(*const u8,)>() + 2 * n::<()>() + n::<bool>() + select;
    let is_null = n::<*mut UcrtFile>() + n::<*const UcrtFile>() + n::<bool>()
        + (n::<*mut UcrtFile>() + n::<*const UcrtFile>()).max(null);
    let len = standard_nodes()["std:len"];
    let ptr = n::<S>() + n::<P>() + n::<*const u8>();
    let cast = n::<*const u8>() + n::<*const c_void>();
    worker + [len, adapter[0], adapter[1], adapter[2], adapter[3], is_null, ptr, cast, acquire, emit, drop]
        .into_iter().max().unwrap()
}

pub(super) fn verify_standard() {
    use crate::cost::record_standard as q;
    let expected = standard_nodes();
    let actual = [
        ("std:get_intrinsic", q::get_intrinsic()),
        ("std:get_index_body", q::get_index_body()),
        ("std:get_index", q::get_index()),
        ("std:get_mut_intrinsic", q::get_mut_intrinsic()),
        ("std:get_mut_body", q::get_mut_body()),
        ("std:get_mut", q::get_mut()),
        ("std:add_intrinsic", q::add_intrinsic()),
        ("std:unchecked", q::unchecked()),
        ("std:unlikely", q::unlikely()),
        ("std:checked_add", q::checked_add()),
        ("std:checked_sub", q::checked_sub()),
        ("std:offset", q::offset()),
        ("std:aggregate", q::aggregate()),
        ("std:offset_len", q::offset_len()),
        ("std:range_get_body", q::range_get_body()),
        ("std:range_get", q::range_get()),
        ("std:range_to_get_body", q::range_to_get_body()),
        ("std:range_to_get", q::range_to_get()),
        ("std:range_index_body", q::range_index_body()),
        ("std:range_to_index_body", q::range_to_index_body()),
        ("std:range_to_index", q::range_to_index()),
    ];
    for (name, actual) in actual {
        assert_eq!(actual.map(u128::from), Some(expected[name]), "{name}");
    }
    assert_eq!(crate::cost::record_query::write_worker::<Ucrt>().map(u128::from), Some(backend_worker()));
}

/// 每个真实直接子槽均可主导峰值，非主导None仍拒绝；所有乘加严格。
pub(super) fn verify_strict_sources() {
    use crate::cost::arithmetic::frame;
    let queries = super::reference::queries();
    let held = super::reference::held();
    for (name, edges) in super::reference::edges() {
        let children: std::vec::Vec<_> = edges.iter().map(|edge| Some(queries[edge] as u64)).collect();
        for index in 0..children.len() {
            let mut changed = children.clone();
            changed[index] = Some(1_000_000 + index as u64);
            assert_eq!(frame(&[(1, Some(held[name] as u64))], &changed), Some(held[name] as u64 + 1_000_000 + index as u64));
            changed[index] = None;
            assert_eq!(frame(&[(1, Some(held[name] as u64))], &changed), None, "{name} child={index}");
        }
    }
    assert_eq!(frame(&[(0, None)], &[]), None);
    assert_eq!(frame(&[(2, Some(u64::MAX))], &[]), None);
    assert_eq!(frame(&[(1, Some(u64::MAX)), (1, Some(1))], &[]), None);
    assert_eq!(frame(&[(1, Some(u64::MAX))], &[Some(1)]), None);
    assert_eq!(frame(&[(1, Some(1))], &[Some(9), None]), None);
    // 每一静态文字来源即使乘数为零也不可将未知吞掉。
    for index in 0..28 {
        let mut terms = [(1, Some(1));28];
        terms[index] = (0, None);
        assert_eq!(frame(&terms, &[]), None);
    }
}
