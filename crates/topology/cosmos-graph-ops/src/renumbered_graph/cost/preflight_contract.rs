//! 十五条真实操作查询边与完整来源的有限独立参考，保持 O 私有。
extern crate std;
use super::*;
use cosmos_foundation::{Error,Result as R};
use core::mem::size_of;
fn z<T>()->u128{size_of::<T>() as u128}
fn schema()->Option<U64SchemaSupportCosts>{cosmos_index::u64_schema_support_costs::<cosmos_graph_schema::VertexKind,cosmos_graph_schema::EdgeKind>()}
fn bitmap()->Option<U8BitmapCheckSupportCosts>{cosmos_index::u8_bitmap_check_support_costs()}
fn g()->Option<u64>{cosmos_graph_schema::directed_renumbered_graph_preflight_control_cost()}
fn p()->Option<u64>{cosmos_graph_producer::directed_renumbered_graph_query_planning_control_cost()}
fn c()->Option<u64>{cosmos_graph_checker::directed_renumbered_graph_query_planning_control_cost()}
fn r64()->Option<u64>{cosmos_runtime::resource_entry_static_control_cost::<u64>()}
fn r8()->Option<u64>{cosmos_runtime::resource_entry_static_control_cost::<u8>()}
fn parent()->u128{2*z::<Error>()+2*z::<R<u64>>()+4*z::<u64>()+z::<bool>()+z::<Option<u64>>()}

#[test]
fn independent_u128_fifteen_direct_calls(){
    assert_eq!(h::query().map(u128::from),Some(parent()));
    let mut s=schema().unwrap();s.two_buffer_cost_query=67;
    let mut b=bitmap().unwrap();b.two_buffer_cost_query=79;
    let actual=direct_calls(&s,&b,Some(11),Some(23),Some(37),Some(41),Some(53));
    // 精确同序：Schema、Checker、Result、06B/09C/09D/09E/09F、09B、V/E排列、R64/R8、QB64/QB8。
    let expected=[11u128,37,37,23,23,23,23,23,37,11,11,41,53,67,79];
    for (at,(a,e)) in actual.into_iter().zip(expected).enumerate(){assert_eq!(a.map(u128::from),Some(e),"直接查询边{at}");}
    let expected=parent()+*expected.iter().max().unwrap();
    assert_eq!(from_sources(Some(s),Some(b),Some(11),Some(23),Some(37),Some(41),Some(53)).map(u128::from),Some(expected));
    let s=schema().unwrap();let b=bitmap().unwrap();
    let gv=u128::from(g().unwrap());let pv=u128::from(p().unwrap());let cv=u128::from(c().unwrap());
    let rv=u128::from(r64().unwrap());let bv=u128::from(r8().unwrap());
    let expected=[gv,cv,cv,pv,pv,pv,pv,pv,cv,gv,gv,rv,bv,u128::from(s.two_buffer_cost_query),u128::from(b.two_buffer_cost_query)];
    for (a,e) in direct_calls(&s,&b,g(),p(),c(),r64(),r8()).into_iter().zip(expected){assert_eq!(a.map(u128::from),Some(e));}
    let expected=parent()+*expected.iter().max().unwrap();
    assert_eq!(preflight_control_cost().map(u128::from),Some(expected));
    std::println!("O={:?}; fifteen={:?}",preflight_control_cost(),direct_calls(&s,&b,g(),p(),c(),r64(),r8()));
}

#[test]
fn private_const_consumption_and_required_sources(){
    const O:Option<u64>=super::super::preflight_control_cost();
    assert_eq!(O,from_sources(schema(),bitmap(),g(),p(),c(),r64(),r8()));
    assert!(O.is_some());
    assert_eq!(from_sources(None,bitmap(),g(),p(),c(),r64(),r8()),None);
    assert_eq!(from_sources(schema(),None,g(),p(),c(),r64(),r8()),None);
    assert_eq!(from_sources(schema(),bitmap(),None,p(),c(),r64(),r8()),None);
    assert_eq!(from_sources(schema(),bitmap(),g(),None,c(),r64(),r8()),None);
    assert_eq!(from_sources(schema(),bitmap(),g(),p(),None,r64(),r8()),None);
    assert_eq!(from_sources(schema(),bitmap(),g(),p(),c(),None,r8()),None);
    assert_eq!(from_sources(schema(),bitmap(),g(),p(),c(),r64(),None),None);
    let mut s=schema().unwrap();s.two_buffer_cost_query=u64::MAX;
    assert_eq!(from_sources(Some(s),bitmap(),g(),p(),c(),r64(),r8()),None);
    let mut b=bitmap().unwrap();b.two_buffer_cost_query=u64::MAX;
    assert_eq!(from_sources(schema(),Some(b),g(),p(),c(),r64(),r8()),None);
    for at in 0..15{
        let mut terms=[Some(1);15];terms[at]=Some(10000);
        assert_eq!(chain(Some(7),&terms),Some(10007));
        terms[at]=None;assert_eq!(chain(Some(0),&terms),None);
    }
    assert_eq!(chain(None,&[Some(1)]),None);assert_eq!(chain(Some(0),&[Some(0)]),Some(0));
    assert_eq!(chain(Some(1),&[Some(u64::MAX-1)]),Some(u64::MAX));
    assert_eq!(chain(Some(1),&[Some(u64::MAX)]),None);
    assert_eq!(sum(&[(0,None)]),None);assert_eq!(sum(&[(2,Some(u64::MAX))]),None);
}
