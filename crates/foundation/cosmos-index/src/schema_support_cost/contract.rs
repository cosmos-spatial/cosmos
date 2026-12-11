//! 新投影逐链独立参考及实际聚合路径的受检合成反例。

extern crate std;

use crate::u64_cost;
use crate::u64_cost::contract::{Oracle, leaves};
use super::{aggregate, inputs};

pub(crate) mod reference;
mod checked;

fn s<T>() -> u128 { core::mem::size_of::<T>() as u128 }

struct VertexKind;
#[repr(align(32))]
struct EdgeKind { _payload: [u64; 17] }

fn chains<const N: usize>(group: &str, actual: [Option<u64>; N], expected: [(&str,u128); N]) -> u128 {
    for (observed,(name,reference)) in actual.into_iter().zip(expected) {
        assert_eq!(observed.map(u128::from),Some(reference),"独立支持链{group}.{name}");
        std::println!("{group}.{name}={reference}");
    }
    expected.into_iter().map(|(_,value)|value).max().unwrap()
}

#[test]
fn independent_u128_every_support_chain_matches_actual_inputs_and_projection() {
    let mut o = Oracle::default();
    leaves::populate(&mut o);
    reference::planning(&mut o);
    let actual = inputs::compute::<VertexKind,EdgeKind>().unwrap();
    let scalar = chains("scalar",actual.scalar,[
        ("error",o.get("error")),("observe",o.get("observe")),("token",o.get("token")),
        ("read",o.get("read")),("to_u64",o.get("to_u64")),("to_usize",o.get("to_usize")),
        ("base_to_u64",o.get("base_to_u64")),("base_to_usize",o.get("base_to_usize")),
        ("base_add",o.get("base_add")),("base_mul",o.get("base_mul")),("base_sub",o.get("support_base_sub")),
        ("slice_len",o.get("support_slice_len")),("size_of_u64",o.get("support_size_of_u64")),("ok_or",o.get("support_ok_or")),
    ]);
    let vertex = reference::domain::<VertexKind>(&mut o);
    let edge = reference::domain::<EdgeKind>(&mut o);
    let domain = chains("domain",actual.domain,[
        ("V.new",vertex[0]),("V.len",vertex[1]),("V.position",vertex[2]),("V.resolve",vertex[3]),
        ("E.new",edge[0]),("E.len",edge[1]),("E.position",edge[2]),("E.resolve",edge[3]),
    ]);
    let layout = chains("layout",actual.layout,[
        ("for_capacity",o.get("layout")),("capacity",o.get("support_layout_capacity")),
        ("allocation_bytes",o.get("support_allocation_bytes")),
    ]);
    let loan = chains("loan",actual.loan,[
        ("len",o.get("loan_len")),("append",o.get("loan_append")),("as_slice",o.get("loan_slice")),
    ]);
    let query = o.get("support_two_buffer_query");
    assert_eq!(actual.two_buffer_cost_query.map(u128::from),Some(query));
    // 共享规划的第七项仍供旧消费者使用；它不在新scalar的准确清单内。
    let shared = u64_cost::planning_leaves::compute(&u64_cost::leaves::compute().unwrap()).unwrap();
    assert_eq!(u128::from(shared.query),o.get("support_property_query"));
    let projected = crate::u64_schema_support_costs::<VertexKind,EdgeKind>().unwrap();
    let observed = [projected.scalar,projected.domain,projected.layout,projected.loan,projected.two_buffer_cost_query];
    assert_eq!(observed.map(u128::from),[scalar,domain,layout,loan,query]);
    std::println!("支持投影scalar/domain/layout/loan/two_buffer_cost_query={observed:?}; capacity={}; 旧共享query={}",
        o.get("support_layout_capacity"),shared.query);
}
