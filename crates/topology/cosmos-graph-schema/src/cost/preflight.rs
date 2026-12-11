//! G0：完整固定 marker schema 先形成，再覆盖 common 与薄查询执行。
//! 所有描述只在 const/inline const 消费；固定 DAG 为 O(1) 时间/空间，无申请、共享写或认证。
use cosmos_index::{U64SchemaSupportCosts, u64_schema_support_costs};
use crate::{VertexKind, EdgeKind};
use super::{frames as h, arithmetic::{sum, maximum}};

/// 账前有限基础包络，单位字节；完整来源失败或任一受检运算失败即 None。
/// 不要求业务总价成功，不包含运行期调用本 const 函数的帧或消费者对象。
pub(crate) const fn source_tree_preflight_base_control_cost() -> Option<u64> {
    from_support(u64_schema_support_costs::<VertexKind, EdgeKind>())
}

const fn from_support(support: Option<U64SchemaSupportCosts>) -> Option<u64> {
    let support = match support { Some(value) => value, None => return None };
    let n = nodes(&support);
    quote(n[0], n[1], n[2], n[3], n[4], n[5])
}

const fn nodes(s: &U64SchemaSupportCosts) -> [Option<u64>; 6] {
    [Some(s.scalar), Some(s.layout), chain(h::to_u64(), &[Some(s.scalar)]),
        chain(h::to_usize(), &[Some(s.scalar)]), chain(h::add64(), &[Some(s.scalar)]),
        chain(h::query(), &[Some(s.scalar)])]
}

/// 六个必需静态来源全部已知才取峰值；这是实际 G0 的聚合接缝。
/// 固定六项 O(1)，None 不替零；无运行期存储、生命周期或线程共享。
const fn quote(scalar: Option<u64>, layout: Option<u64>, to_u64: Option<u64>,
    to_usize: Option<u64>, add64: Option<u64>, query: Option<u64>) -> Option<u64> {
    maximum(&[scalar, layout, to_u64, to_usize, add64, query])
}

/// 完整父加严格串行子峰值；N 个子项时间 O(N)、额外空间 O(1)，仅 const 消费。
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
    fn reference_frames() -> [u128; 4] { [z::<usize>()+z::<Option<u64>>()+z::<u64>()+z::<Error>()+z::<R<u64>>(),
z::<u64>()+z::<Option<usize>>()+z::<usize>()+z::<Error>()+z::<R<usize>>(),
3*z::<u64>()+z::<Option<u64>>()+z::<Error>()+z::<R<u64>>(),
z::<Option<u64>>()+z::<u64>()+z::<Error>()+z::<R<u64>>()] }
    fn compare(actual: &[Option<u64>], expected: &[u128]) {
        assert_eq!(actual.len(), expected.len());
        for (at,(actual,expected)) in actual.iter().zip(expected).enumerate() {
            assert_eq!(actual.map(u128::from),Some(*expected),"独立父/节点 {at}");
        }
    }
    #[test]
    fn independent_frames_each_child_dominance_and_checked_boundary() {
        let expected=reference_frames();
        compare(&[h::to_u64(),h::to_usize(),h::add64(),h::query()],&expected);
        for (&parent,&children) in expected.iter().zip(&[1,1,1,1]) {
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
    fn support(scalar:u64,layout:u64)->U64SchemaSupportCosts { U64SchemaSupportCosts {scalar,layout,domain:7,loan:11,two_buffer_cost_query:13} }
fn evaluate(scalar:u64,layout:u64) {
    let f=reference_frames();
    let s=support(scalar,layout);
    let expected=[scalar as u128,layout as u128,f[0]+scalar as u128,f[1]+scalar as u128,f[2]+scalar as u128,f[3]+scalar as u128];
    compare(&nodes(&s),&expected);
    assert_eq!(from_support(Some(s)),Some(*expected.iter().max().unwrap() as u64));
}
#[test]
fn independent_g0_nodes_and_full_source_gate() {
    evaluate(19,23); evaluate(10000,1); evaluate(1,10000);
    assert_eq!(from_support(None),None);
    for at in 0..6 {
        let mut terms=[Some(1);6]; terms[at]=Some(u64::MAX);
        assert_eq!(quote(terms[0],terms[1],terms[2],terms[3],terms[4],terms[5]),Some(u64::MAX));
        terms[(at+1)%6]=None;
        assert_eq!(quote(terms[0],terms[1],terms[2],terms[3],terms[4],terms[5]),None);
    }
    assert_eq!(from_support(Some(support(u64::MAX,0))),None);
    let s=cosmos_index::u64_schema_support_costs::<VertexKind,EdgeKind>().unwrap();
    let f=reference_frames();
    let scalar=u128::from(s.scalar);
    let expected=[scalar,u128::from(s.layout),f[0]+scalar,f[1]+scalar,f[2]+scalar,f[3]+scalar];
    compare(&nodes(&s),&expected);
    assert_eq!(const{source_tree_preflight_base_control_cost()},Some(*expected.iter().max().unwrap() as u64));
    std::println!("G0={:?}",const{source_tree_preflight_base_control_cost()});
}
}

#[cfg(test)]
#[path = "contract/preflight_gate.rs"]
mod gate_contract;
