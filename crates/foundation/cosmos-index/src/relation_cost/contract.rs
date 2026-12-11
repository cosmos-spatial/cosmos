//! 独立 u128 参数/局部/返回图；逐项核非主导链，不以最终最大值代替覆盖。

extern crate std;
use cosmos_foundation::{Error, Result};
use crate::{RelationView, u64_cost};
use crate::u64_cost::contract::{Oracle, algorithm, leaves, planning, source};

mod relation;
mod plan;

fn s<T>() -> u128 { core::mem::size_of::<T>() as u128 }

#[test]
fn independent_u128_all_relation_and_planning_chains_match() {
    let mut o = Oracle::default();
    leaves::populate(&mut o); source::populate(&mut o); algorithm::populate(&mut o); planning::populate(&mut o);
    relation::populate(&mut o); plan::populate(&mut o);
    let leaf = u64_cost::leaves::compute().unwrap();
    let loan = u64_cost::loan::compute::<u64>().unwrap();
    let source = u64_cost::source::compute::<u8>(&leaf).unwrap();
    let target = u64_cost::source::compute::<u16>(&leaf).unwrap();
    let p = super::planning::compute(&leaf).unwrap();
    let r = super::algorithm::compute::<u8,u16>(&leaf,&source,&target,p.slice_len).unwrap();
    for (name,actual) in [
        ("relation_offsets_step",r.offsets_step),("relation_targets_step",r.targets_step),
        ("relation_check",r.check),("relation_row_bounds",r.row_bounds),("relation_len",r.len),
        ("relation_target_count",r.target_count),("relation_target_at",r.target_at),
        ("relation_check_domains",r.check_domains),("relation_total_target_count",r.total_target_count),
        ("relation_slice_len",p.slice_len),("relation_size_of_u64",p.size_of_u64),
        ("base_add",p.base_add),("base_mul",p.base_mul),("relation_base_sub",p.base_sub),
        ("relation_ok_or",p.ok_or),("relation_query",p.query),
        ("prefix",u64_cost::prefix_cost(&leaf,&loan).unwrap()),
        ("layout",u64_cost::layout::compute::<u64>().unwrap()),
        ("relation_allocation_query",u64_cost::layout::allocation_query::<u64>().unwrap()),
        ("old_query",u64_cost::old_query::compute().unwrap()),
        ("domain_new",source.domain_new),("domain_new",target.domain_new),
        ("domain_len",source.domain_len),("domain_len",target.domain_len),
        ("domain_position",source.domain_position),("domain_position",target.domain_position),
        ("domain_resolve",source.domain_resolve),("domain_resolve",target.domain_resolve),
        ("base_to_u64",leaf.base_to_u64),("error",leaf.error),
    ] {
        let expected = o.get(name);
        assert_eq!(u128::from(actual),expected,"独立具名链 {name}");
        std::println!("{name}={actual}");
    }
    let expected = ["prefix","relation_check","relation_len","relation_target_count","relation_target_at","relation_check_domains","relation_total_target_count",
        "domain_new","domain_new","domain_position","domain_resolve","layout","relation_allocation_query",
        "relation_slice_len","relation_size_of_u64","base_to_u64","base_add","base_mul","relation_base_sub",
        "relation_ok_or","old_query","relation_query","error"].iter().map(|name|o.get(name)).max().unwrap();
    let actual = crate::relation_control_cost::<u8,u16>().unwrap();
    assert_eq!(u128::from(actual),expected);
    assert_eq!(crate::u64_index_control_cost::<u8>().unwrap(),1604,"旧05A单一前缀公式保持");
    std::println!("C05C1={actual}; RV={}; R_RV={}; Error={}; R_tuple={}",
        s::<RelationView<'_,'_,'_,'_,u8,u16>>(),s::<Result<RelationView<'_,'_,'_,'_,u8,u16>>>(),s::<Error>(),s::<Result<(u64,u64)>>());
}

#[test]
fn checked_const_non_dominant_overflow_and_none_propagate() {
    let mut leaf = u64_cost::leaves::compute().unwrap();
    let source = u64_cost::source::compute::<u8>(&leaf).unwrap();
    let target = u64_cost::source::compute::<u16>(&leaf).unwrap();
    leaf.read = u64::MAX;
    assert!(super::algorithm::compute::<u8,u16>(&leaf,&source,&target,24).is_none());
    const fn max_cannot_hide_missing_child() -> Option<u64> {
        let small = take_cost!(u64_cost::arithmetic::add(u64::MAX,1));
        Some(largest!(1024,small))
    }
    assert_eq!(max_cannot_hide_missing_child(),None);
    assert_eq!(u64_cost::arithmetic::multiply(u64::MAX,2),None);
    assert_eq!(u64_cost::arithmetic::add(u64::MAX,0),Some(u64::MAX));
}
