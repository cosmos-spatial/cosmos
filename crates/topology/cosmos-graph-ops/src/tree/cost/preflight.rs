//! T：旧 checked 辅助和 07E 查询执行，保守引用 G/P/C/R64。
use super::{frames as h, arithmetic::{sum, maximum}};
/// const 私有包络，K 仅 Sized；未知/溢出为 None，O(1)，无申请或业务调用。
pub(in crate::tree) const fn preflight_control_cost<K>() -> Option<u64> {
    quote(cosmos_graph_schema::owned_source_tree_preflight_control_cost::<K>(),
        cosmos_graph_producer::owned_source_tree_query_planning_control_cost::<K>(),
        cosmos_graph_checker::owned_source_tree_query_planning_control_cost::<K>(),
        cosmos_runtime::resource_entry_static_control_cost::<u64>())
}
const fn quote(g: Option<u64>, p: Option<u64>, c: Option<u64>, runtime: Option<u64>) -> Option<u64> {
    maximum(&nodes(g,p,c,runtime))
}
const fn nodes(g: Option<u64>, p: Option<u64>, c: Option<u64>, runtime: Option<u64>) -> [Option<u64>; 5] {
    let combine = chain(h::combine(), &[g]);
    [chain(h::observe(), &[g]), chain(h::to_u64(), &[g]), chain(h::add64(), &[g]), combine,
        chain(h::query(), &[p,c,runtime,combine])]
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
    fn reference_frames() -> [u128; 5] { [z::<cosmos_foundation::CancellationToken<'_>>()+z::<bool>()+z::<R<()>>()+z::<Error>(),
z::<usize>()+2*z::<Error>()+z::<Option<u64>>()+2*z::<R<u64>>(),
2*z::<u64>()+2*z::<Error>()+z::<Option<u64>>()+2*z::<R<u64>>(),
2*z::<Error>()+2*z::<R<u64>>()+5*z::<u64>()+z::<bool>()+z::<Option<u64>>(),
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
        assert_eq!(super::super::query::combine(7,7,7,11),Ok(18));
    }

    #[test]
    fn independent_frames_each_child_dominance_and_checked_boundary() {
        let expected=reference_frames();
        compare(&[h::observe(),h::to_u64(),h::add64(),h::combine(),h::query()],&expected);
        for (&parent,&children) in expected.iter().zip(&[1,1,1,1,4]) {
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
fn independent_t_checked_auxiliary_and_each_query_child() {
    let f=reference_frames();
    for at in 0..4 {
        let mut v=[17u64;4];v[at]=10000;
        let [g,p,c,r]=v;let combine=f[3]+g as u128;
        let expected=[f[0]+g as u128,f[1]+g as u128,f[2]+g as u128,combine,
            f[4]+(p as u128).max(c as u128).max(r as u128).max(combine)];
        compare(&nodes(Some(g),Some(p),Some(c),Some(r)),&expected);
        assert_eq!(quote(Some(g),Some(p),Some(c),Some(r)),Some(*expected.iter().max().unwrap() as u64));
        let mut args=v.map(Some);args[at]=None;
        assert_eq!(quote(args[0],args[1],args[2],args[3]),None);
    }
    assert_eq!(quote(Some(0),Some(0),Some(0),Some(u64::MAX)),None);
    let g=u128::from(const{cosmos_graph_schema::owned_source_tree_preflight_control_cost::<()>()}.unwrap());
    let p=u128::from(const{cosmos_graph_producer::owned_source_tree_query_planning_control_cost::<()>()}.unwrap());
    let c=u128::from(const{cosmos_graph_checker::owned_source_tree_query_planning_control_cost::<()>()}.unwrap());
    let r=u128::from(const{cosmos_runtime::resource_entry_static_control_cost::<u64>()}.unwrap());
    let combine=f[3]+g;
    let expected=[f[0]+g,f[1]+g,f[2]+g,combine,f[4]+p.max(c).max(r).max(combine)];
    compare(&nodes(Some(g as u64),Some(p as u64),Some(c as u64),Some(r as u64)),&expected);
    assert_eq!(const{preflight_control_cost::<()>()},Some(*expected.iter().max().unwrap() as u64));
    std::println!("T={:?}",const{preflight_control_cost::<()>()});
}
}
