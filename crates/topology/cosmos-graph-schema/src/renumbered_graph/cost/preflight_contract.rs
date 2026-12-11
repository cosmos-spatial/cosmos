//! 本图 G 的逐 H/布局/查询独立 u128 参考；低层已批准来源直接真实取得。
extern crate std;
use super::*;
use cosmos_foundation::{Error, Result as R};
use core::mem::size_of;
fn z<T>() -> u128 { size_of::<T>() as u128 }
fn peak(v: &[u128]) -> u128 { *v.iter().max().unwrap() }
fn equal(actual: Option<u64>, expected: u128) { assert_eq!(actual.map(u128::from), Some(expected)); }
fn source() -> U64SchemaSupportCosts {
    cosmos_index::u64_schema_support_costs::<crate::VertexKind, crate::EdgeKind>().unwrap()
}

// 每个原完整 H 单独列槽；没有调用被测节点或聚合器生成期望。
fn expected(s: &U64SchemaSupportCosts) -> [u128; 9] {
    type L = crate::DirectedRenumberedGraphLayout;
    type X = cosmos_memory::BufferLayout<u64>;
    let d=z::<u64>(); let u=z::<usize>(); let e=z::<Error>(); let r=z::<R<u64>>(); let o=z::<Option<u64>>(); let b=z::<bool>();
    let add=3*d+o+e+r;
    let to_usize=d+z::<Option<usize>>()+u+e+z::<R<usize>>();
    let read=z::<&[u64]>()+u+z::<Option<&u64>>()+d+e+r;
    let write=z::<&mut [usize]>()+2*u+z::<Option<&mut usize>>()+z::<&mut usize>()+e+z::<R<()>>();
    let layout=8*d+r+z::<[u64;23]>()+z::<[usize;24]>()+3*u+z::<R<usize>>()+z::<&[u64]>()+z::<&mut [usize]>()+z::<R<()>>()+z::<R<X>>()+z::<X>()+z::<L>()+z::<R<L>>()+e;
    let allocation=z::<&L>()+z::<X>();
    let query=o+d+e+r;
    let property=2*e+2*r+2*d+o;
    let origins=2*e+2*r+3*d+b+o;
    let graph=2*e+2*r+4*d+b+o;
    for (actual, reference) in [
        (crate::cost::add64_frame(),add),(crate::cost::to_usize_frame(),to_usize),(crate::cost::read64_frame(),read),
        (h::write_boundary(),write),(h::layout(),layout),(h::allocation(),allocation),(crate::cost::query_frame(),query),
        (crate::vertex_property::query_frame(),property),(crate::edge_property::query_frame(),property),
        (crate::origins::query_frame(),origins),(crate::reference_property::query_frame(),property),(h::query(),graph),
    ] { equal(actual, reference); }
    let scalar=u128::from(s.scalar);
    let get_mut=z::<&mut [usize]>()+u+z::<Option<&mut usize>>();
    let qadd=add+scalar; let qusize=to_usize+scalar; let qread=read+scalar;
    let qwrite=write+peak(&[get_mut,scalar]);
    let qlayout=layout+peak(&[qadd,qusize,qread,qwrite,u128::from(s.layout),scalar]);
    // 06A 与排列/关系薄查询都保留完整 Option/u64/Result/Error 和唯一 Error 子调用；不靠数值大小推断支配。
    let j06a=query+scalar;
    let jv=property+peak(&[j06a,scalar]); let je=property+peak(&[j06a,scalar]);
    let jo=origins+peak(&[j06a,j06a,scalar]); let jr=property+peak(&[j06a,scalar]);
    let jg=graph+peak(&[j06a,jv,je,jo,jr,scalar]);
    // 同时核实际链组合接缝，防止最终最大值掩盖较小布局子链错误。
    equal(chain(crate::cost::add64_frame(), &[Some(s.scalar)]),qadd);
    equal(chain(crate::cost::to_usize_frame(), &[Some(s.scalar)]),qusize);
    equal(chain(crate::cost::read64_frame(), &[Some(s.scalar)]),qread);
    equal(chain(h::write_boundary(), &[super::super::support::usize_get_mut(),Some(s.scalar)]),qwrite);
    [scalar,qlayout,allocation,j06a,jv,je,jo,jr,jg]
}

#[test]
fn independent_u128_layout_and_schema_query_closure() {
    let s=source(); let reference=expected(&s);
    for (actual, expected) in nodes(&s).into_iter().zip(reference) { equal(actual,expected); }
    equal(from_schema(Some(source())),peak(&reference));
    const G: Option<u64> = directed_renumbered_graph_preflight_control_cost();
    equal(G,peak(&reference));
    assert_eq!(crate::directed_renumbered_graph_preflight_control_cost(),G);
    std::println!("G={:?}; nodes={:?}",G,nodes(&s));
}

#[test]
fn required_sources_and_strict_composition() {
    assert_eq!(from_schema(None),None);
    for at in 0..9 {
        let mut dominant=[Some(1);9]; dominant[at]=Some(10000);
        assert_eq!(quote(dominant),Some(10000));
        let mut unknown=[Some(0);9]; unknown[0]=Some(u64::MAX); unknown[at]=None;
        assert_eq!(quote(unknown),None,"必需槽{at}");
    }
    for width in [1,2,3,6] {
        let mut terms=std::vec![Some(1);width];
        assert_eq!(chain(None,&terms),None);
        for at in 0..width { terms[at]=None; assert_eq!(chain(Some(0),&terms),None); terms[at]=Some(1); }
    }
    assert_eq!(quote([Some(0);9]),Some(0));
    assert_eq!(chain(Some(0),&[Some(0)]),Some(0));
    assert_eq!(chain(Some(1),&[Some(u64::MAX-1)]),Some(u64::MAX));
    assert_eq!(chain(Some(1),&[Some(u64::MAX)]),None);
    assert_eq!(sum(&[(0,None)]),None);
    assert_eq!(sum(&[(2,Some(u64::MAX))]),None);
    let mut scalar=source(); scalar.scalar=u64::MAX; assert_eq!(from_schema(Some(scalar)),None);
    let mut layout=source(); layout.layout=u64::MAX; assert_eq!(from_schema(Some(layout)),None);
}

#[test]
fn extracted_usize_get_mut_keeps_old_support() {
    let mutable=z::<&mut [usize]>()+z::<usize>()+z::<Option<&mut usize>>();
    equal(super::super::support::usize_get_mut(),mutable);
    let capacity=u128::from(cosmos_memory::buffer_layout_capacity_control_cost::<u64>().unwrap());
    let for_capacity=u128::from(cosmos_memory::buffer_layout_for_capacity_control_cost::<u64>().unwrap());
    let immutable=z::<&[usize]>()+z::<usize>()+z::<Option<&usize>>();
    let split=z::<&[u64]>()+z::<usize>()+z::<Option<(&[u64],&[u64])>>();
    equal(super::super::support::quote(),peak(&[capacity,for_capacity,immutable,mutable,split]));
}
