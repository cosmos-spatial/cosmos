//! G：owned 布局和查询执行；完整旧布局包络先形成，不以业务 parent/support 成功为前件。
use super::{frames as h, parent, arithmetic::{sum, maximum}};

/// 树创建账前布局与查询的保守控制包络，单位字节；K 仅需 Sized。
/// 必须在 const/inline const 消费；任一必需来源或受检和失败为 None。
/// 不表示最小峰值、机器栈、存储或认证资格；消费者自计运行期对象。
/// 固定 DAG 为 O(1) 时间/空间，无申请、取消、诊断、生命周期或线程共享。
pub const fn owned_source_tree_preflight_control_cost<K>() -> Option<u64> {
    quote(crate::tree::cost::source_tree_preflight_control_cost::<K>())
}

const fn quote(g1: Option<u64>) -> Option<u64> { maximum(&nodes(g1)) }

const fn nodes(g1: Option<u64>) -> [Option<u64>; 7] {
    let combine = chain(parent::combine_frame(), &[g1]);
    [g1, chain(h::layout_new(), &[g1]), h::tree_start(),
        chain(h::element_count(), &[g1]), h::allocation(), combine,
        chain(parent::query_frame(), &[g1, combine])]
}

/// 完整父加严格子峰值，N 项 O(N)/O(1)，仅 const；全部未知先传播。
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
    fn reference_frames() -> [u128; 6] { {
type L0=crate::SourceTreeLayout; type L=crate::OwnedSourceTreeLayout; type X=cosmos_memory::BufferLayout<u64>;
[4*z::<u64>()+2*z::<usize>()+z::<R<L0>>()+z::<L0>()+z::<&L0>()+2*z::<R<u64>>()+z::<R<X>>()+z::<X>()+z::<R<usize>>()+z::<L>()+z::<R<L>>()+2*z::<Error>(),
z::<&L>()+z::<usize>(),z::<&L>()+z::<&X>()+z::<usize>(),z::<&L>()+z::<X>(),
2*z::<Error>()+2*z::<R<u64>>()+4*z::<u64>()+z::<bool>()+z::<Option<u64>>(),
2*z::<Error>()+3*z::<R<u64>>()+3*z::<u64>()+z::<Option<u64>>()]
} }
    fn compare(actual: &[Option<u64>], expected: &[u128]) {
        assert_eq!(actual.len(), expected.len());
        for (at,(actual,expected)) in actual.iter().zip(expected).enumerate() {
            assert_eq!(actual.map(u128::from),Some(*expected),"独立父/节点 {at}");
        }
    }
    // 真实运行期组合必须接受并列最大子值；11+7=18 是独立手写期望。
    #[test]
    fn runtime_combine_equal_children() {
        assert_eq!(super::super::query::combine(7,11,7),Ok(18));
    }

    #[test]
    fn independent_frames_each_child_dominance_and_checked_boundary() {
        let expected=reference_frames();
        compare(&[h::layout_new(),h::tree_start(),h::element_count(),h::allocation(),parent::combine_frame(),parent::query_frame()],&expected);
        for (&parent,&children) in expected.iter().zip(&[1,0,1,0,1,2]) {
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
fn independent_g_layout_owned_query_and_unknown() {
    let f=reference_frames();
    for g in [0u64,17,10000] {
        let v=g as u128; let combine=f[4]+v;
        let expected=[v,f[0]+v,f[1],f[2]+v,f[3],combine,f[5]+v.max(combine)];
        compare(&nodes(Some(g)),&expected);
        assert_eq!(quote(Some(g)),Some(*expected.iter().max().unwrap() as u64));
    }
    assert_eq!(quote(None),None); assert_eq!(quote(Some(u64::MAX)),None);
    let g=u128::from(const{crate::tree::cost::source_tree_preflight_control_cost::<()>()}.unwrap());
    let combine=f[4]+g;
    let expected=[g,f[0]+g,f[1],f[2]+g,f[3],combine,f[5]+g.max(combine)];
    compare(&nodes(Some(g as u64)),&expected);
    assert_eq!(const{owned_source_tree_preflight_control_cost::<()>()},Some(*expected.iter().max().unwrap() as u64));
    std::println!("G={:?}",const{owned_source_tree_preflight_control_cost::<()>()});
}
}
