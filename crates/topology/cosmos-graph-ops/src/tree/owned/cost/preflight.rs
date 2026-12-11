//! O：owned 查询、布局/bitmap 规划及旧辅助的 const 包络，不包含最终 create/E0。
use cosmos_index::U8BitmapCheckSupportCosts;
use super::{frames as h, parent, arithmetic::{sum, maximum}};
/// 后继 owned 子树专用保守包络，字节；K 仅 Sized，仅 const/inline const 消费。
/// 完整 bitmap、G/T/P/C/R64 任一未知或运算失败为 None；消费者自计运行期对象。
/// 不含运行期执行本 const 辅助的参数、局部和表；运行期保留的 Option/成功值另计。
/// 固定 DAG O(1) 时间/空间，无申请、取消、诊断、权限、生命周期或并发共享。
pub(in crate::tree::owned) const fn preflight_control_cost<K>() -> Option<u64> {
    quote(cosmos_graph_schema::owned_source_tree_preflight_control_cost::<K>(),
        crate::tree::cost::preflight_control_cost::<K>(),
        cosmos_graph_producer::owned_source_tree_query_planning_control_cost::<K>(),
        cosmos_graph_checker::owned_source_tree_query_planning_control_cost::<K>(),
        cosmos_runtime::resource_entry_static_control_cost::<u64>(), cosmos_index::u8_bitmap_check_support_costs())
}
const fn quote(g: Option<u64>, t: Option<u64>, p: Option<u64>, c: Option<u64>, runtime: Option<u64>,
    bitmap: Option<U8BitmapCheckSupportCosts>) -> Option<u64> {
    let bm = match bitmap { Some(value) => value, None => return None };
    maximum(&nodes(g,t,p,c,runtime,&bm))
}
const fn nodes(g: Option<u64>, t: Option<u64>, p: Option<u64>, c: Option<u64>, runtime: Option<u64>,
    bm: &U8BitmapCheckSupportCosts) -> [Option<u64>; 4] {
    let combine = chain(parent::combine_frame(), &[g]);
    [t, combine, chain(parent::query_frame(), &[t,p,c,runtime,combine]),
        chain(h::plan(), &[g,t,Some(bm.bytes),Some(bm.layout)])]
}
/// 完整父加全部必需子峰值；N 项 O(N)/O(1)，仅 const，不丢失非主导未知。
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
    fn reference_frames() -> [u128; 3] { {
type L0=cosmos_graph_schema::SourceTreeLayout;type L=cosmos_graph_schema::OwnedSourceTreeLayout;type X8=cosmos_memory::BufferLayout<u8>;type Plan=(L0,L,X8);
[2*z::<Error>()+2*z::<R<u64>>()+8*z::<u64>()+z::<bool>()+z::<Option<u64>>(),
2*z::<Error>()+3*z::<R<u64>>()+7*z::<u64>()+z::<Option<u64>>(),
5*z::<u64>()+2*z::<usize>()+z::<bool>()+z::<R<L0>>()+z::<L0>()+z::<R<L>>()+z::<L>()+z::<&L0>()+z::<R<u64>>()+z::<R<usize>>()+z::<R<X8>>()+z::<X8>()+z::<Plan>()+z::<R<Plan>>()+2*z::<Error>()]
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
        assert_eq!(super::super::query::combine(7,7,7,7,7,11,7),Ok(18));
    }

    #[test]
    fn independent_frames_each_child_dominance_and_checked_boundary() {
        let expected=reference_frames();
        compare(&[parent::combine_frame(),parent::query_frame(),h::plan()],&expected);
        for (&parent,&children) in expected.iter().zip(&[1,5,4]) {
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
    fn bitmap(bytes:u64,layout:u64)->U8BitmapCheckSupportCosts { U8BitmapCheckSupportCosts {bytes,prepare:3,reset:5,mark:7,layout,two_buffer_cost_query:11} }
#[test]
fn independent_o_query_plan_nodes_and_complete_bitmap() {
    let f=reference_frames();
    for at in 0..7 {
        let mut v=[17u64;7];v[at]=10000;
        let [g,t,p,c,r,bytes,layout]=v;let bm=bitmap(bytes,layout);
        let combine=f[0]+g as u128;
        let query=f[1]+[t as u128,p as u128,c as u128,r as u128,combine].into_iter().max().unwrap();
        let plan=f[2]+[g,t,bytes,layout].into_iter().map(u128::from).max().unwrap();
        let expected=[t as u128,combine,query,plan];
        compare(&nodes(Some(g),Some(t),Some(p),Some(c),Some(r),&bm),&expected);
        assert_eq!(quote(Some(g),Some(t),Some(p),Some(c),Some(r),Some(bm)),Some(*expected.iter().max().unwrap() as u64));
    }
    for at in 0..5 {
        let mut v=[Some(10000);5];v[at]=None;
        assert_eq!(quote(v[0],v[1],v[2],v[3],v[4],Some(bitmap(1,1))),None);
    }
    assert_eq!(quote(Some(1),Some(1),Some(1),Some(1),Some(1),None),None);
    assert_eq!(quote(Some(0),Some(0),Some(0),Some(0),Some(0),Some(bitmap(u64::MAX,0))),None);
    let g=u128::from(const{cosmos_graph_schema::owned_source_tree_preflight_control_cost::<()>()}.unwrap());
    let t=u128::from(const{crate::tree::cost::preflight_control_cost::<()>()}.unwrap());
    let p=u128::from(const{cosmos_graph_producer::owned_source_tree_query_planning_control_cost::<()>()}.unwrap());
    let c=u128::from(const{cosmos_graph_checker::owned_source_tree_query_planning_control_cost::<()>()}.unwrap());
    let r=u128::from(const{cosmos_runtime::resource_entry_static_control_cost::<u64>()}.unwrap());
    let bm=cosmos_index::u8_bitmap_check_support_costs().unwrap();
    let combine=f[0]+g;
    let query=f[1]+[t,p,c,r,combine].into_iter().max().unwrap();
    let plan=f[2]+[g,t,u128::from(bm.bytes),u128::from(bm.layout)].into_iter().max().unwrap();
    let expected=[t,combine,query,plan];
    compare(&nodes(Some(g as u64),Some(t as u64),Some(p as u64),Some(c as u64),Some(r as u64),&bm),&expected);
    assert_eq!(const{super::super::preflight_control_cost::<()>()},Some(*expected.iter().max().unwrap() as u64));
    std::println!("O={:?}",const{super::super::preflight_control_cost::<()>()});
    struct NonCopy(core::cell::Cell<u8>);
    struct Borrowed<'a>(&'a core::cell::Cell<u8>);
    fn borrowed<'a>(_: &'a core::cell::Cell<u8>) -> Option<u64> { const{preflight_control_cost::<Borrowed<'a>>()} }
    let cell=core::cell::Cell::new(1);
    let noncopy=NonCopy(core::cell::Cell::new(2));
    let borrowed_marker=Borrowed(&cell);
    assert_eq!(noncopy.0.get(),2);assert_eq!(borrowed_marker.0.get(),1);
    assert_eq!(const{preflight_control_cost::<NonCopy>()},const{preflight_control_cost::<()>()});
    assert_eq!(borrowed(&cell),const{preflight_control_cost::<()>()});
}
}
