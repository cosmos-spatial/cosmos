
    extern crate std;
    use super::*;
    use core::mem::size_of;
    use cosmos_foundation::{Error, Result as R};
    fn z<X>() -> u128 { size_of::<X>() as u128 }
    fn reference_frames() -> [u128; 1] { [2*z::<Error>()+2*z::<R<u64>>()+z::<Option<u64>>()+4*z::<u64>()+z::<bool>()] }
    fn compare(actual: &[Option<u64>], expected: &[u128]) {
        assert_eq!(actual.len(), expected.len());
        for (at,(actual,expected)) in actual.iter().zip(expected).enumerate() {
            assert_eq!(actual.map(u128::from),Some(*expected),"独立父/节点 {at}");
        }
    }
    #[test]
    fn independent_frames_each_child_dominance_and_checked_boundary() {
        let expected=reference_frames();
        compare(&[h::query()],&expected);
        for (&parent,&children) in expected.iter().zip(&[1]) {
            if children==0 { continue; }
            let parent=u64::try_from(parent).unwrap();
            for dominant in 0..children {
                let mut values=std::vec![Some(1);children];
                values[dominant]=Some(10000);
                assert_eq!(chain(Some(parent),&values),Some(parent+10000));
                for missing in 0..children {
                    let mut unknown=values.clone();unknown[missing]=None;
                    assert_eq!(chain(Some(parent),&unknown),None,"非主导未知也传播");
                }
                values[dominant]=Some(u64::MAX-parent);
                assert_eq!(chain(Some(parent),&values),Some(u64::MAX));
                values[dominant]=Some(u64::MAX-parent+1);
                assert_eq!(chain(Some(parent),&values),None);
            }
            assert_eq!(chain(None,&std::vec![Some(1);children]),None);
        }
        assert_eq!(chain(Some(0),&[None]),None);
        assert_eq!(sum(&[(0,None)]),None);
        assert_eq!(sum(&[(1,Some(u64::MAX)),(1,Some(1))]),None);
        assert_eq!(sum(&[(2,Some(u64::MAX))]),None);
    }
    #[test]
fn independent_j06b_and_schema_required() {
    let f=reference_frames();
    for g in [0u64,29,10000] { assert_eq!(quote(Some(g)),Some((f[0]+g as u128) as u64)); }
    assert_eq!(quote(None),None); assert_eq!(quote(Some(u64::MAX)),None);
    let g=u128::from(const{cosmos_graph_schema::owned_source_tree_preflight_control_cost::<()>()}.unwrap());
    assert_eq!(const{directed_query_planning_control_cost::<()>()},Some((f[0]+g) as u64));
    std::println!("J06B={:?}",const{directed_query_planning_control_cost::<()>()});
}

/// 本图五 H/Q 的独立参考；原树测试正文与完整路径保持。
#[test]
fn independent_u128_five_query_closures() {
    let d=z::<u64>(); let e=z::<Error>(); let r=z::<R<u64>>(); let o=z::<Option<u64>>(); let b=z::<bool>();
    let frames=[2*e+2*r+4*d+b+o,2*e+2*r+3*d+b+o,2*e+2*r+3*d+b+o,2*e+2*r+3*d+b+o,2*e+2*r+3*d+b+o];
    compare(&[h::query(),crate::u64_columns::query_frame(),crate::origins::query_frame(),crate::reference_columns::query_frame(),crate::endpoint_columns::query_frame()],&frames);
    for g in [0u64,29,10000] {
        let expected=frames.map(|h|h+u128::from(g));
        compare(&graph_nodes(Some(g)),&expected);
        assert_eq!(from_schema(Some(g)).map(u128::from),expected.into_iter().max());
    }
    let g=const{cosmos_graph_schema::directed_renumbered_graph_preflight_control_cost()}.unwrap();
    let expected=frames.map(|h|h+u128::from(g));
    compare(&graph_nodes(Some(g)),&expected);
    const P:Option<u64>=directed_renumbered_graph_query_planning_control_cost();
    assert_eq!(P.map(u128::from),expected.into_iter().max());
    assert_eq!(crate::directed_renumbered_graph_query_planning_control_cost(),P);
    std::println!("P={P:?}; five={:?}",graph_nodes(Some(g)));
}

#[test]
fn required_sources_and_strict_composition() {
    assert_eq!(from_schema(None),None);
    assert_eq!(from_schema(Some(u64::MAX)),None);
    for actual in graph_nodes(None) { assert_eq!(actual,None); }
    assert_eq!(chain(None,&[Some(1)]),None);
    assert_eq!(chain(Some(0),&[None]),None);
    assert_eq!(chain(Some(0),&[Some(0)]),Some(0));
    assert_eq!(chain(Some(1),&[Some(u64::MAX-1)]),Some(u64::MAX));
    assert_eq!(chain(Some(1),&[Some(u64::MAX)]),None);
    assert_eq!(sum(&[(0,None)]),None);
    assert_eq!(sum(&[(2,Some(u64::MAX))]),None);
    for at in 0..5 {
        let mut terms=[Some(0);5];terms[0]=Some(u64::MAX);terms[at]=None;
        assert_eq!(maximum(&terms),None);
    }
}
