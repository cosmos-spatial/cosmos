//! 独立u128分别建立新帧与子链；所有非主导项亦逐项比较。

extern crate std;
use cosmos_foundation::{Error, Result};
use cosmos_memory::BufferLayout;
use crate::u64_cost;
use crate::u64_cost::contract::{Oracle, algorithm, leaves, planning, source};

mod property;
mod plan;

fn s<T>() -> u128 { core::mem::size_of::<T>() as u128 }

#[test]
fn independent_u128_all_property_and_planning_chains_match() {
    let mut o = Oracle::default();
    leaves::populate(&mut o); source::populate(&mut o); algorithm::populate(&mut o); planning::populate(&mut o);
    property::populate(&mut o); plan::populate(&mut o);
    let leaf = u64_cost::leaves::compute().unwrap();
    let loan = u64_cost::loan::compute::<u64>().unwrap();
    let source = u64_cost::source::compute::<u8>(&leaf).unwrap();
    let bound = crate::permutation_control_cost::<u8>().unwrap();
    assert_eq!(bound,2290,"旧C05B保持，独立逐帧参考另作直接回归");
    let p = super::algorithm::compute::<u8>(&leaf,&loan,&source,bound).unwrap();
    let plan = super::planning::compute(&leaf).unwrap();
    for (name,actual) in [
        ("property_source_domain",p.domain),("property_source_values",p.values),("property_scalar",p.scalar),
        ("property_len",p.len),("property_position",p.position),("property_read",p.read),
        ("property_permutation",p.permutation),("property_check_domains",p.domains),
        ("property_step",p.step),("property_migrate",p.migrate),
        ("property_slice_len",plan.slice_len),("property_size_of_u64",plan.size_of_u64),
        ("base_add",plan.base_add),("base_mul",plan.base_mul),("property_base_sub",plan.base_sub),
        ("property_ok_or",plan.ok_or),("property_query",plan.query),
        ("layout",u64_cost::layout::compute::<u64>().unwrap()),
        ("layout",u64_cost::layout::compute::<u8>().unwrap()),
        ("property_bytes64",u64_cost::layout::allocation_query::<u64>().unwrap()),
        ("property_bytes8",u64_cost::layout::allocation_query::<u8>().unwrap()),
        ("old_query",u64_cost::old_query::compute().unwrap()),
        ("source_new",source.new),("source_len",source.len),("domain_new",source.domain_new),
        ("domain_position",source.domain_position),("domain_resolve",source.domain_resolve),
        ("base_to_u64",leaf.base_to_u64),("error",leaf.error),("approved_permutation_bound",bound),
    ] {
        assert_eq!(u128::from(actual),o.get(name),"独立具名链{name}");
        std::println!("{name}={actual}");
    }
    // Layout两种T的完整Result布局相同；元素值不进入规划控制帧。
    assert_eq!(s::<Result<BufferLayout<u64>>>(),s::<Result<BufferLayout<u8>>>());
    let expected = ["property_source_domain","property_source_values","property_scalar","property_len",
        "property_position","property_read","property_permutation","property_check_domains","property_step",
        "property_migrate","source_new","source_len","domain_new","domain_position","domain_resolve",
        "layout","property_bytes64","property_bytes8","property_slice_len","property_size_of_u64",
        "base_to_u64","base_add","base_mul","property_base_sub","property_ok_or","old_query",
        "property_query","error","approved_permutation_bound"].iter().map(|n|o.get(n)).max().unwrap();
    let actual = crate::u64_property_control_cost::<u8>().unwrap();
    assert_eq!(u128::from(actual),expected);
    std::println!("C05C2={actual}; P={}; R_P={}; Error={}",s::<crate::U64PropertyView<'_,'_,u8>>(),s::<Result<crate::U64PropertyView<'_,'_,u8>>>(),s::<Error>());
}

#[test]
fn checked_cost_non_dominant_overflow_and_unknown_propagate() {
    let mut leaf = u64_cost::leaves::compute().unwrap();
    let loan = u64_cost::loan::compute::<u64>().unwrap();
    let source = u64_cost::source::compute::<u8>(&leaf).unwrap();
    leaf.read = u64::MAX;
    assert!(super::algorithm::compute::<u8>(&leaf,&loan,&source,2290).is_none());
    const fn missing_non_dominant() -> Option<u64> {
        let small = take_cost!(u64_cost::arithmetic::add(u64::MAX,1));
        Some(largest!(2290,small))
    }
    assert_eq!(missing_non_dominant(),None);
    assert_eq!(u64_cost::arithmetic::multiply(u64::MAX,2),None);
    assert_eq!(u64_cost::arithmetic::add(u64::MAX,0),Some(u64::MAX));
}
