//! G1：旧树布局与 07A 查询执行的有限包络，逐父复用所属 H。
//! 仅 const 消费，O(1) 时间/空间；未知及溢出拒绝，无申请、认证或共享写。
use super::{frames as h, arithmetic::{sum, maximum}};

/// K 仅需 Sized；以 G0、Index 真实静态来源覆盖旧布局和查询，包括业务错误返回。
pub(in crate::tree) const fn source_tree_preflight_control_cost<K>() -> Option<u64> {
    quote(crate::cost::source_tree_preflight_base_control_cost(),
        cosmos_index::u64_source_preflight_control_cost::<K>())
}

const fn quote(g0: Option<u64>, index: Option<u64>) -> Option<u64> {
    maximum(&nodes(g0, index))
}

const fn nodes(g0: Option<u64>, index: Option<u64>) -> [Option<u64>; 7] {
    [g0, index, chain(h::layout_new(), &[g0]), h::layout_node_count(),
        chain(h::layout_element_count(), &[g0]), h::layout_allocation(),
        chain(h::query(), &[index, g0])]
}

/// 完整父加全部必需子项的严格峰值；N 项 O(N)/O(1)，只在 const 消费。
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
    fn reference_frames() -> [u128; 5] { {
type L=crate::SourceTreeLayout; type X=cosmos_memory::BufferLayout<u64>;
[4*z::<u64>()+z::<bool>()+2*z::<R<u64>>()+z::<R<X>>()+z::<X>()+z::<R<usize>>()+z::<usize>()+z::<L>()+z::<Error>()+z::<R<L>>(),
z::<&L>()+z::<usize>(),z::<&L>()+z::<usize>(),z::<&L>()+z::<X>(),
2*z::<Error>()+2*z::<R<u64>>()+z::<Option<u64>>()+4*z::<u64>()+z::<bool>()]
} }
    fn compare(actual: &[Option<u64>], expected: &[u128]) {
        assert_eq!(actual.len(), expected.len());
        for (at,(actual,expected)) in actual.iter().zip(expected).enumerate() {
            assert_eq!(actual.map(u128::from),Some(*expected),"独立父/节点 {at}");
        }
    }
    #[test]
    fn independent_frames_each_child_dominance_and_checked_boundary() {
        let expected=reference_frames();
        compare(&[h::layout_new(),h::layout_node_count(),h::layout_element_count(),h::layout_allocation(),h::query()],&expected);
        for (&parent,&children) in expected.iter().zip(&[1,0,1,0,2]) {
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
    fn evaluate(g:u64,i:u64) {
    let f=reference_frames(); let g=g as u128; let i=i as u128;
    let expected=[g,i,f[0]+g,f[1],f[2]+g,f[3],f[4]+g.max(i)];
    compare(&nodes(Some(g as u64),Some(i as u64)),&expected);
    assert_eq!(quote(Some(g as u64),Some(i as u64)),Some(*expected.iter().max().unwrap() as u64));
}
#[test]
fn independent_g1_layout_query_and_required_inputs() {
    evaluate(17,29); evaluate(10000,1); evaluate(1,10000);
    assert_eq!(quote(None,Some(1)),None); assert_eq!(quote(Some(1),None),None);
    assert_eq!(quote(Some(0),Some(u64::MAX)),None);
    let f=reference_frames();
    let g=u128::from(const{crate::cost::source_tree_preflight_base_control_cost()}.unwrap());
    let i=u128::from(const{cosmos_index::u64_source_preflight_control_cost::<()>()}.unwrap());
    let expected=[g,i,f[0]+g,f[1],f[2]+g,f[3],f[4]+g.max(i)];
    compare(&nodes(Some(g as u64),Some(i as u64)),&expected);
    assert_eq!(const{source_tree_preflight_control_cost::<()>()},Some(*expected.iter().max().unwrap() as u64));
    std::println!("G1={:?}",const{source_tree_preflight_control_cost::<()>()});
}
}
