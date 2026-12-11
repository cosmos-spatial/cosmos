//! J07B 查询执行的 const 包络，复用所属查询 H 与真实 Schema/J06B 来源。
use super::{frames as h, arithmetic::{sum, maximum}};
/// K 仅 Sized；必需未知/受检溢出为 None；O(1)，无申请、业务调用或共享写。
pub(in crate::tree) const fn source_tree_query_planning_control_cost<K>() -> Option<u64> {
    quote(cosmos_graph_schema::owned_source_tree_preflight_control_cost::<K>(),
        crate::cost::directed_query_planning_control_cost::<K>())
}
const fn quote(g: Option<u64>, j06b: Option<u64>) -> Option<u64> {
    chain(h::query(), &[g, j06b])
}
/// 完整父加全部必需子峰值；N 项 O(N)/O(1)，仅 const。
const fn chain(parent: Option<u64>, children: &[Option<u64>]) -> Option<u64> {
    sum(&[(1, parent), (1, maximum(children))])
}


#[cfg(test)]
mod contract {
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
        for (&parent,&children) in expected.iter().zip(&[2]) {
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
fn independent_j07b_each_child_and_unknown() {
    let f=reference_frames();
    for (g,j) in [(17,29),(10000,1),(1,10000),(29,29)] {
        assert_eq!(quote(Some(g),Some(j)),Some((f[0]+u128::from(g.max(j))) as u64));
    }
    assert_eq!(quote(None,Some(1)),None); assert_eq!(quote(Some(1),None),None);
    assert_eq!(quote(Some(0),Some(u64::MAX)),None);
    let g=u128::from(const{cosmos_graph_schema::owned_source_tree_preflight_control_cost::<()>()}.unwrap());
    let j=u128::from(const{crate::cost::directed_query_planning_control_cost::<()>()}.unwrap());
    assert_eq!(const{source_tree_query_planning_control_cost::<()>()},Some((f[0]+g.max(j)) as u64));
    std::println!("J07B={:?}",const{source_tree_query_planning_control_cost::<()>()});
}
}
