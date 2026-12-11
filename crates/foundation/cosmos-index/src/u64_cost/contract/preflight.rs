//! 私有投影的逐项独立宽整数参考，以及未知与受检边界的实际接线。

extern crate std;

use cosmos_foundation::{Error, Result};
use crate::u64_cost::{arithmetic, domain, leaves, query, source};
use crate::u64_cost::contract::{Oracle, leaves as reference_leaves, source as reference_source};
use super::{from_leaves, metadata_control_cost, project, ptr_metadata_control_cost, slice_len_control_cost};

struct Marker;
struct NonCopyMarker { _payload: [u64; 17] }
struct BorrowedMarker<'a> { _borrow: &'a u8 }

fn s<T>() -> u128 { core::mem::size_of::<T>() as u128 }

fn chain(oracle: &Oracle, group: &str, name: &str, actual: u64) {
    let expected = oracle.get(name);
    assert_eq!(u128::from(actual), expected, "独立参考 {group}.{name}");
    std::println!("{group}.{name}={actual}");
}

/// expected 仅由原测试独立叶/来源图及三层参数、局部和返回重新建立。
/// 各层分别比较，最终 max 不得掩盖非主导来源；K 不需要实例或额外 trait。
fn verify<K>() {
    let kind = core::any::type_name::<K>();
    let mut oracle = Oracle::default();
    reference_leaves::populate(&mut oracle);
    reference_source::populate_for::<K>(&mut oracle);
    oracle.frame("preflight_query", &[], &[s::<Option<u64>>(), s::<u64>()], s::<Result<u64>>(), true, &["error"]);
    oracle.frame("ptr_metadata", &[s::<*const [u64]>()], &[], s::<usize>(), false, &[]);
    oracle.frame("metadata", &[s::<*const [u64]>()], &[], s::<usize>(), false, &["ptr_metadata"]);
    oracle.frame("slice_len_full", &[s::<&[u64]>()], &[s::<*const [u64]>()], s::<usize>(), false, &["metadata"]);

    let leaf = leaves::compute().expect("实际完整 Leaves 必须可形成");
    for (name, actual) in [
        ("error",leaf.error),("observe",leaf.observe),("token",leaf.token),("read",leaf.read),
        ("to_usize",leaf.to_usize),("to_u64",leaf.to_u64),("count",leaf.count),
        ("base_to_usize",leaf.base_to_usize),("base_to_u64",leaf.base_to_u64),
        ("base_add",leaf.base_add),("native_add",leaf.native_add),
    ] { chain(&oracle,kind,name,actual); }
    let domain = domain::compute::<K>(&leaf).expect("实际完整 Domain 必须可形成");
    for (name, actual) in [
        ("domain_new",domain.new),("domain_len",domain.len),
        ("domain_position",domain.position),("domain_resolve",domain.resolve),
    ] { chain(&oracle,kind,name,actual); }
    let source = source::compute::<K>(&leaf).expect("实际完整 Source 必须可形成");
    for (name, actual) in [
        ("source_new",source.new),("source_len",source.len),("source_position",source.position),
        ("source_resolve",source.resolve),("source_read",source.read),("source_key",source.key),
        ("view_source_at",source.source_at),("view_key_at",source.key_at_rank),("view_len",source.view_len),
        ("domain_new",source.domain_new),("domain_len",source.domain_len),
        ("domain_position",source.domain_position),("domain_resolve",source.domain_resolve),
    ] { chain(&oracle,kind,name,actual); }
    chain(&oracle,kind,"preflight_query",query::query_execution_control_cost(Some(leaf.error)).unwrap());
    chain(&oracle,kind,"ptr_metadata",ptr_metadata_control_cost().unwrap());
    chain(&oracle,kind,"metadata",metadata_control_cost().unwrap());
    chain(&oracle,kind,"slice_len_full",slice_len_control_cost().unwrap());

    let expected_new = oracle.get("source_new").checked_add(oracle.get("slice_len_full")).unwrap();
    let actual_new = project(Some(sample(source.new,0)),Some(0),slice_len_control_cost()).unwrap();
    assert_eq!(u128::from(actual_new),expected_new,"新创建上界必须单独匹配");
    let expected = expected_new.max(oracle.get("source_len")).max(oracle.get("preflight_query"));
    let expected = u64::try_from(expected).expect("独参最终值须可精确表示");
    let actual = const { crate::u64_source_preflight_control_cost::<K>() };
    assert_eq!(actual,Some(expected));
    assert_eq!(from_leaves::<K>(Some(leaf)),actual,"实际完整上游接线一致");
    std::println!("{kind}: new_complete={actual_new}; preflight={expected}; Error={}; Option_u64={}; Result_u64={}; slice_ref={}; slice_ptr={}; usize={}",
        s::<Error>(),s::<Option<u64>>(),s::<Result<u64>>(),s::<&[u64]>(),s::<*const [u64]>(),s::<usize>());
}

fn verify_borrowed<'a>(_: &'a u8) { verify::<BorrowedMarker<'a>>(); }

#[test]
fn complete_sources_len_layers_and_projection_match_independent_u128_for_real_kinds() {
    verify::<Marker>();
    verify::<NonCopyMarker>();
    let local = 7;
    verify_borrowed(&local);
}

/// 仅测试实际聚合接缝；完整数值记录不是 Source 或资源/认证凭据。
const fn sample(new: u64, len: u64) -> source::SourceCosts {
    source::SourceCosts {
        new,len,position:0,resolve:0,read:0,key:0,source_at:0,key_at_rank:0,view_len:0,
        domain_new:0,domain_len:0,domain_position:0,domain_resolve:0,
    }
}

#[test]
fn actual_project_strict_unknowns_dominance_and_add_boundaries() {
    assert_eq!(from_leaves::<Marker>(None),None);
    assert_eq!(project(None,Some(u64::MAX),Some(u64::MAX)),None);
    assert_eq!(project(Some(sample(0,u64::MAX)),None,Some(0)),None,"非主导 query 未知必须拒绝");
    assert_eq!(project(Some(sample(0,u64::MAX)),Some(u64::MAX),None),None,"非主导 len 未知必须拒绝");
    assert_eq!(project(Some(sample(0,0)),Some(0),Some(0)),Some(0),"已知零不是未知");
    assert_eq!(project(Some(sample(5,3)),Some(4),Some(2)),Some(7),"完整 new 主导");
    assert_eq!(project(Some(sample(1,9)),Some(5),Some(2)),Some(9),"Source.len 主导");
    assert_eq!(project(Some(sample(1,2)),Some(11),Some(3)),Some(11),"query 主导");
    assert_eq!(project(Some(sample(u64::MAX-5,0)),Some(0),Some(5)),Some(u64::MAX));
    assert_eq!(project(Some(sample(u64::MAX-4,0)),Some(0),Some(5)),None,"完整 new 的加法不可饱和");
}

/// 先传播 Option 未知再乘；复用真实受检原语，不把 0×None 改成零。
const fn scale(input: Option<u64>, count: u64) -> Option<u64> {
    arithmetic::multiply(take_cost!(input),count)
}

#[test]
fn complete_upstream_and_checked_failures_reach_actual_projection() {
    let mut leaf = leaves::compute().unwrap();
    leaf.error = u64::MAX;
    assert!(domain::compute::<Marker>(&leaf).is_none(),"完整 Domain 的未选链真实失败");
    assert_eq!(from_leaves::<Marker>(Some(leaf)),None);
    let mut leaf = leaves::compute().unwrap();
    leaf.to_u64 = u64::MAX;
    assert!(source::compute::<Marker>(&leaf).is_none(),"完整 Source.new 真实失败");
    assert_eq!(from_leaves::<Marker>(Some(leaf)),None);
    assert_eq!(query::query_execution_control_cost(None),None);
    let own_query = s::<Option<u64>>() + s::<u64>() + s::<Result<u64>>() + s::<Error>();
    let own_query = u64::try_from(own_query).unwrap();
    assert_eq!(query::query_execution_control_cost(Some(u64::MAX-own_query)),Some(u64::MAX));
    let query_overflow = query::query_execution_control_cost(Some(u64::MAX-own_query+1));
    assert_eq!(query_overflow,None);
    const ADD: Option<u64> = arithmetic::add(u64::MAX,1);
    const MULTIPLY: Option<u64> = arithmetic::multiply(u64::MAX,2);
    const ZERO_UNKNOWN: Option<u64> = scale(ADD,0);
    assert_eq!(ZERO_UNKNOWN,None);
    for missing in [ADD,MULTIPLY,ZERO_UNKNOWN,query_overflow] {
        assert_eq!(project(Some(sample(0,u64::MAX)),missing,Some(0)),None);
    }
    assert_eq!(scale(Some(7),0),Some(0));
    assert_eq!(project(Some(sample(0,0)),scale(Some(7),0),Some(0)),Some(0));
    assert_eq!(arithmetic::multiply(u64::MAX,1),Some(u64::MAX));
    assert_eq!(arithmetic::size::<usize>().map(u128::from),Some(s::<usize>()));
    // 本机完整尺寸可表示；其不可表示终态通过同一实际 project 的 None 注入验证。
    assert_eq!(project(Some(sample(0,u64::MAX)),Some(u64::MAX),None),None);
}
