//! P：J06B/J07B/owned Producer 查询执行；不接业务 parent 或 scalar 的成功门槛。
use super::{parent, arithmetic::{sum, maximum}};
/// 查询执行的保守控制包络，字节；K 仅 Sized，必须在 const/inline const 消费。
/// 任一必需来源未知或受检和失败为 None；消费者自计运行期对象。
/// 不含运行期执行本 const 辅助的参数、局部和表；运行期保留的 Option/成功值另计。
/// 固定 DAG O(1) 时间/空间，无申请、取消、诊断、认证、生命周期或并发共享。
pub const fn owned_source_tree_query_planning_control_cost<K>() -> Option<u64> {
    quote(cosmos_graph_schema::owned_source_tree_preflight_control_cost::<K>(),
        crate::cost::directed_query_planning_control_cost::<K>(),
        crate::tree::cost::source_tree_query_planning_control_cost::<K>())
}
const fn quote(g: Option<u64>, j06b: Option<u64>, j07b: Option<u64>) -> Option<u64> {
    maximum(&nodes(g, j06b, j07b))
}
const fn nodes(g: Option<u64>, j06b: Option<u64>, j07b: Option<u64>) -> [Option<u64>; 4] {
    let combine = chain(parent::combine_frame(), &[g]);
    [j06b, j07b, combine, chain(parent::query_frame(), &[g, j07b, combine])]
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
    fn reference_frames() -> [u128; 2] { [2*z::<Error>()+2*z::<R<u64>>()+5*z::<u64>()+z::<bool>()+z::<Option<u64>>(),
2*z::<Error>()+3*z::<R<u64>>()+4*z::<u64>()+z::<Option<u64>>()] }
    fn compare(actual: &[Option<u64>], expected: &[u128]) {
        assert_eq!(actual.len(), expected.len());
        for (at,(actual,expected)) in actual.iter().zip(expected).enumerate() {
            assert_eq!(actual.map(u128::from),Some(*expected),"独立父/节点 {at}");
        }
    }
    // 真实运行期组合必须接受并列最大子值；11+7=18 是独立手写期望。
    #[test]
    fn runtime_combine_equal_children() {
        assert_eq!(super::super::query::combine(7,7,11,7),Ok(18));
    }

    #[test]
    fn independent_frames_each_child_dominance_and_checked_boundary() {
        let expected=reference_frames();
        compare(&[parent::combine_frame(),parent::query_frame()],&expected);
        for (&parent,&children) in expected.iter().zip(&[1,3]) {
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
fn independent_p_every_node_and_required_input() {
    let f=reference_frames();
    for at in 0..3 {
        let mut v=[17u64;3]; v[at]=10000;
        let [g,j06b,j07b]=v; let combine=f[0]+g as u128;
        let expected=[j06b as u128,j07b as u128,combine,f[1]+(g as u128).max(j07b as u128).max(combine)];
        compare(&nodes(Some(g),Some(j06b),Some(j07b)),&expected);
        assert_eq!(quote(Some(g),Some(j06b),Some(j07b)),Some(*expected.iter().max().unwrap() as u64));
        let mut args=v.map(Some); args[at]=None;
        assert_eq!(quote(args[0],args[1],args[2]),None);
    }
    assert_eq!(quote(Some(u64::MAX),Some(0),Some(0)),None);
    let g=u128::from(const{cosmos_graph_schema::owned_source_tree_preflight_control_cost::<()>()}.unwrap());
    let j06=u128::from(const{crate::cost::directed_query_planning_control_cost::<()>()}.unwrap());
    let j07=u128::from(const{crate::tree::cost::source_tree_query_planning_control_cost::<()>()}.unwrap());
    let combine=f[0]+g;
    let expected=[j06,j07,combine,f[1]+g.max(j07).max(combine)];
    compare(&nodes(Some(g as u64),Some(j06 as u64),Some(j07 as u64)),&expected);
    assert_eq!(const{owned_source_tree_query_planning_control_cost::<()>()},Some(*expected.iter().max().unwrap() as u64));
    std::println!("P={:?}",const{owned_source_tree_query_planning_control_cost::<()>()});
}
}
