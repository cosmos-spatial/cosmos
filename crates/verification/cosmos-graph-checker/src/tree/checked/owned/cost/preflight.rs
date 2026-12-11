//! C：owned Checker 与 Result 分别核算；完整 schema 先于 shared-result 静态投影。
use cosmos_index::U64SchemaSupportCosts;
use super::{parent, arithmetic::{sum, maximum}};
/// 查询执行的保守控制包络，字节；K 仅 Sized，必须在 const/inline const 消费。
/// schema、各查询静态来源或受检和失败为 None，不要求业务 parent/support 成功。
/// 不含运行期执行本 const 辅助的参数、局部和表；运行期保留的 Option/成功值另计。
/// 固定 DAG O(1) 时间/空间，无申请、取消、诊断、认证或线程共享，不代表机器栈。
pub const fn owned_source_tree_query_planning_control_cost<K>() -> Option<u64> {
    let schema = match cosmos_index::u64_schema_support_costs::<K,K>() { Some(value) => value, None => return None };
    let shared = cosmos_runtime::shared_result_query_planning_control_cost(Some(schema.two_buffer_cost_query));
    quote(cosmos_graph_schema::owned_source_tree_preflight_control_cost::<K>(),
        crate::tree::cost::source_tree_query_planning_control_cost::<K>(), Some(schema), shared)
}
const fn quote(g: Option<u64>, j07c: Option<u64>, schema: Option<U64SchemaSupportCosts>,
    shared: Option<u64>) -> Option<u64> {
    let s = match schema { Some(value) => value, None => return None };
    maximum(&nodes(g, j07c, &s, shared))
}
const fn nodes(g: Option<u64>, j07c: Option<u64>, s: &U64SchemaSupportCosts,
    shared: Option<u64>) -> [Option<u64>; 5] {
    let check_combine = chain(parent::combine_frame(2), &[Some(s.scalar)]);
    let result_combine = chain(parent::combine_frame(1), &[Some(s.scalar)]);
    [j07c, check_combine, chain(parent::query_frame(2), &[g, j07c, check_combine]),
        result_combine, chain(parent::query_frame(1), &[shared, result_combine])]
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
    fn reference_frames() -> [u128; 4] { [2*z::<Error>()+2*z::<R<u64>>()+5*z::<u64>()+z::<bool>()+z::<Option<u64>>(),
2*z::<Error>()+3*z::<R<u64>>()+4*z::<u64>()+z::<Option<u64>>(),
2*z::<Error>()+2*z::<R<u64>>()+4*z::<u64>()+z::<bool>()+z::<Option<u64>>(),
2*z::<Error>()+3*z::<R<u64>>()+3*z::<u64>()+z::<Option<u64>>()] }
    fn compare(actual: &[Option<u64>], expected: &[u128]) {
        assert_eq!(actual.len(), expected.len());
        for (at,(actual,expected)) in actual.iter().zip(expected).enumerate() {
            assert_eq!(actual.map(u128::from),Some(*expected),"独立父/节点 {at}");
        }
    }
    // 真实运行期组合必须接受并列最大子值；11+7=18 是独立手写期望。
    #[test]
    fn runtime_combine_equal_children() {
        assert_eq!(super::super::query::combine_check(7,7,11,7),Ok(18));
        assert_eq!(super::super::query::combine_result(7,11,7),Ok(18));
    }

    #[test]
    fn independent_frames_each_child_dominance_and_checked_boundary() {
        let expected=reference_frames();
        compare(&[parent::combine_frame(2),parent::query_frame(2),parent::combine_frame(1),parent::query_frame(1)],&expected);
        for (&parent,&children) in expected.iter().zip(&[1,3,1,2]) {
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
    fn support(scalar:u64)->U64SchemaSupportCosts { U64SchemaSupportCosts {scalar,domain:3,layout:5,loan:7,two_buffer_cost_query:11} }
#[test]
fn independent_c_checker_and_result_separate_and_required_sources() {
    let f=reference_frames();
    for at in 0..4 {
        let mut v=[17u64;4];v[at]=10000;
        let [g,j,shared,scalar]=v;let s=support(scalar);
        let cc=f[0]+scalar as u128;let rc=f[2]+scalar as u128;
        let cq=f[1]+(g as u128).max(j as u128).max(cc);
        let rq=f[3]+(shared as u128).max(rc);
        let expected=[j as u128,cc,cq,rc,rq];
        compare(&nodes(Some(g),Some(j),&s,Some(shared)),&expected);
        assert_eq!(quote(Some(g),Some(j),Some(s),Some(shared)),Some(*expected.iter().max().unwrap() as u64));
    }
    for at in 0..3 {
        let mut v=[Some(10000);3];v[at]=None;
        assert_eq!(quote(v[0],v[1],Some(support(1)),v[2]),None);
    }
    assert_eq!(quote(Some(1),Some(1),None,Some(1)),None);
    assert_eq!(quote(Some(0),Some(0),Some(support(u64::MAX)),Some(0)),None);
    let s=cosmos_index::u64_schema_support_costs::<(),()>().unwrap();
    let g=u128::from(const{cosmos_graph_schema::owned_source_tree_preflight_control_cost::<()>()}.unwrap());
    let j=u128::from(const{crate::tree::cost::source_tree_query_planning_control_cost::<()>()}.unwrap());
    let shared=u128::from(cosmos_runtime::shared_result_query_planning_control_cost(Some(s.two_buffer_cost_query)).unwrap());
    let cc=f[0]+u128::from(s.scalar);let rc=f[2]+u128::from(s.scalar);
    let expected=[j,cc,f[1]+g.max(j).max(cc),rc,f[3]+shared.max(rc)];
    compare(&nodes(Some(g as u64),Some(j as u64),&s,Some(shared as u64)),&expected);
    assert_eq!(const{owned_source_tree_query_planning_control_cost::<()>()},Some(*expected.iter().max().unwrap() as u64));
    std::println!("C={:?}",const{owned_source_tree_query_planning_control_cost::<()>()});
}
}
