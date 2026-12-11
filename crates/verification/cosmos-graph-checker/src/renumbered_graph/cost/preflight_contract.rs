//! 七查询与 combine 的独立 u128 参考；所有真实来源从所属接口取得。
extern crate std;
use super::*;
use cosmos_foundation::{Error,Result as R};
use core::mem::size_of;
fn z<T>()->u128{size_of::<T>() as u128}
fn peak(v:&[u128])->u128{*v.iter().max().unwrap()}
fn equal(a:Option<u64>,e:u128){assert_eq!(a.map(u128::from),Some(e));}
fn schema()->Option<U64SchemaSupportCosts>{cosmos_index::u64_schema_support_costs::<cosmos_graph_schema::VertexKind,cosmos_graph_schema::EdgeKind>()}
fn g()->Option<u64>{cosmos_graph_schema::directed_renumbered_graph_preflight_control_cost()}
fn qm()->Option<u64>{cosmos_memory::shared_query_planning_control_cost()}
fn r64()->Option<u64>{cosmos_runtime::resource_entry_static_control_cost::<u64>()}
fn r8()->Option<u64>{cosmos_runtime::resource_entry_static_control_cost::<u8>()}

fn reference(s:&U64SchemaSupportCosts,g:u128,qm:u128,r64:u128,r8:u128)->[u128;7]{
    let e=z::<Error>();let r=z::<R<u64>>();let d=z::<u64>();let o=z::<Option<u64>>();let b=z::<bool>();
    let q06c=2*e+3*r+5*d+o;
    let combine=2*e+2*r+6*d+b+o;
    let endpoint=2*e+2*r+4*d+b+o;
    let property=2*e+2*r+3*d+b+o;
    let graph=2*e+2*r+4*d+b+o;
    for (a,e) in [(crate::cost::query_frame(),q06c),(crate::cost::combine_frame(),combine),
        (crate::endpoint_renumbering::query_frame(),endpoint),(crate::u64_columns::query_frame(),property),
        (crate::origins::query_frame(),property),(crate::reference_columns::query_frame(),property),(h::query(),graph)]{equal(a,e);}
    let scalar=u128::from(s.scalar);
    let qcombine=combine+scalar;
    equal(chain(crate::cost::combine_frame(),&[Some(s.scalar)]),qcombine);
    let j06c=q06c+peak(&[g,qm,u128::from(s.two_buffer_cost_query),qcombine,scalar]);
    let j09b=endpoint+g;
    let j09c=property+peak(&[j09b,g]);
    let j09d=property+peak(&[g,j09b]);
    let j09e=property+peak(&[j09b,g]);
    let jgc=graph+peak(&[g,j09c,j09d,j09e,j06c,r64,r8]);
    // QD 属于已批准 Runtime 来源；实参只来自同一完整 Schema 的 QB64，不复制其公式。
    let qd=u128::from(cosmos_runtime::shared_result_query_planning_control_cost(Some(s.two_buffer_cost_query)).unwrap());
    let jgr=graph+peak(&[g,qd]);
    [j06c,j09b,j09c,j09d,j09e,jgc,jgr]
}

#[test]
fn independent_u128_seven_query_closures(){
    let s=schema().unwrap();let gv=g().unwrap();let mv=qm().unwrap();let rv=r64().unwrap();let bv=r8().unwrap();
    let expected=reference(&s,gv.into(),mv.into(),rv.into(),bv.into());
    for (a,e) in nodes(&s,Some(gv),Some(mv),Some(rv),Some(bv)).into_iter().zip(expected){equal(a,e);}
    equal(from_sources(schema(),g(),qm(),r64(),r8()),peak(&expected));
    const C:Option<u64>=directed_renumbered_graph_query_planning_control_cost();
    equal(C,peak(&expected));assert_eq!(crate::directed_renumbered_graph_query_planning_control_cost(),C);
    // 用互异小值及高 QB64 使 QD 成为结果查询的实际主导来源，避免正常 G 掩盖接错输入。
    let mut s=schema().unwrap();s.scalar=7;s.two_buffer_cost_query=10000;
    let expected=reference(&s,11,23,37,41);
    for (a,e) in nodes(&s,Some(11),Some(23),Some(37),Some(41)).into_iter().zip(expected){equal(a,e);}
    std::println!("C={C:?}; seven={:?}",nodes(&schema().unwrap(),g(),qm(),r64(),r8()));
}

#[test]
fn required_sources_and_strict_composition(){
    assert_eq!(from_sources(None,g(),qm(),r64(),r8()),None);
    assert_eq!(from_sources(schema(),None,qm(),r64(),r8()),None);
    assert_eq!(from_sources(schema(),g(),None,r64(),r8()),None);
    assert_eq!(from_sources(schema(),g(),qm(),None,r8()),None);
    assert_eq!(from_sources(schema(),g(),qm(),r64(),None),None);
    let mut s=schema().unwrap();s.scalar=u64::MAX;
    assert_eq!(from_sources(Some(s),g(),qm(),r64(),r8()),None);
    let mut s=schema().unwrap();s.two_buffer_cost_query=u64::MAX;
    assert_eq!(from_sources(Some(s),g(),qm(),r64(),r8()),None);
    assert_eq!(cosmos_runtime::shared_result_query_planning_control_cost(None),None);
    for width in [1,2,5,7]{
        let mut values=std::vec![Some(1);width];
        assert_eq!(chain(None,&values),None);
        for at in 0..width{
            values[at]=Some(10000);assert_eq!(chain(Some(7),&values),Some(10007));
            values[at]=None;assert_eq!(chain(Some(0),&values),None);values[at]=Some(1);
        }
    }
    assert_eq!(chain(Some(0),&[Some(0)]),Some(0));
    assert_eq!(chain(Some(1),&[Some(u64::MAX-1)]),Some(u64::MAX));
    assert_eq!(chain(Some(1),&[Some(u64::MAX)]),None);
    assert_eq!(sum(&[(0,None)]),None);assert_eq!(sum(&[(2,Some(u64::MAX))]),None);
}
