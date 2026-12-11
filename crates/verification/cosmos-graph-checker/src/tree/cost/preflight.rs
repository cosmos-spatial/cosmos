//! J07C：五个真实子查询的执行，完整 schema/bitmap 必须先形成。
use cosmos_index::{U64SchemaSupportCosts, U8BitmapCheckSupportCosts};
use super::{owner_frames as h, arithmetic::{sum, maximum}};
/// K 仅 Sized；不依赖 Producer，const 中覆盖查询错误返回；O(1)，无申请/共享写。
pub(in crate::tree) const fn source_tree_query_planning_control_cost<K>() -> Option<u64> {
    quote(cosmos_graph_schema::owned_source_tree_preflight_control_cost::<K>(),
        cosmos_index::u64_schema_support_costs::<K,K>(), cosmos_index::u8_bitmap_check_support_costs(),
        cosmos_memory::shared_query_planning_control_cost(), cosmos_runtime::resource_entry_static_control_cost::<u8>())
}
const fn quote(g: Option<u64>, schema: Option<U64SchemaSupportCosts>, bitmap: Option<U8BitmapCheckSupportCosts>,
    memory: Option<u64>, runtime: Option<u64>) -> Option<u64> {
    let s = match schema { Some(value) => value, None => return None };
    let bm = match bitmap { Some(value) => value, None => return None };
    maximum(&nodes(g, &s, &bm, memory, runtime))
}
const fn nodes(g: Option<u64>, s: &U64SchemaSupportCosts, bm: &U8BitmapCheckSupportCosts,
    memory: Option<u64>, runtime: Option<u64>) -> [Option<u64>; 2] {
    let combine = chain(h::combine(), &[Some(s.scalar)]);
    [combine, chain(h::query(), &[g, memory, Some(s.two_buffer_cost_query),
        Some(bm.two_buffer_cost_query), runtime, combine])]
}
/// 完整父加全部必需子峰值；N 项 O(N)/O(1)，仅 const，未知先传播。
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
    fn reference_frames() -> [u128; 2] { [2*z::<Error>()+2*z::<R<u64>>()+8*z::<u64>()+z::<bool>()+z::<Option<u64>>(),
2*z::<Error>()+3*z::<R<u64>>()+7*z::<u64>()+z::<Option<u64>>()] }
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
        compare(&[h::combine(),h::query()],&expected);
        for (&parent,&children) in expected.iter().zip(&[1,6]) {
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
    fn support(scalar:u64,query:u64)->U64SchemaSupportCosts { U64SchemaSupportCosts {scalar,domain:3,layout:5,loan:7,two_buffer_cost_query:query} }
fn bitmap(query:u64)->U8BitmapCheckSupportCosts { U8BitmapCheckSupportCosts {bytes:2,prepare:3,reset:5,mark:7,layout:11,two_buffer_cost_query:query} }
#[test]
fn independent_j07c_all_six_children_and_complete_records() {
    let f=reference_frames();
    for at in 0..6 {
        let mut v=[17u64;6]; v[at]=10000;
        let [g,m,sq,bq,r,scalar]=v; let s=support(scalar,sq); let bm=bitmap(bq);
        let combine=f[0]+scalar as u128;
        let query=f[1]+[g as u128,m as u128,sq as u128,bq as u128,r as u128,combine].into_iter().max().unwrap();
        compare(&nodes(Some(g),&s,&bm,Some(m),Some(r)),&[combine,query]);
        assert_eq!(quote(Some(g),Some(s),Some(bm),Some(m),Some(r)),Some(query as u64));
    }
    for at in 0..3 {
        let mut v=[Some(10000);3];v[at]=None;
        assert_eq!(quote(v[0],Some(support(1,1)),Some(bitmap(1)),v[1],v[2]),None);
    }
    assert_eq!(quote(Some(1),None,Some(bitmap(1)),Some(1),Some(1)),None);
    assert_eq!(quote(Some(1),Some(support(1,1)),None,Some(1),Some(1)),None);
    assert_eq!(quote(Some(0),Some(support(u64::MAX,0)),Some(bitmap(0)),Some(0),Some(0)),None);
    let s=cosmos_index::u64_schema_support_costs::<(),()>().unwrap();
    let bm=cosmos_index::u8_bitmap_check_support_costs().unwrap();
    let g=u128::from(const{cosmos_graph_schema::owned_source_tree_preflight_control_cost::<()>()}.unwrap());
    let m=u128::from(const{cosmos_memory::shared_query_planning_control_cost()}.unwrap());
    let r=u128::from(const{cosmos_runtime::resource_entry_static_control_cost::<u8>()}.unwrap());
    let combine=f[0]+u128::from(s.scalar);
    let query=f[1]+[g,m,u128::from(s.two_buffer_cost_query),u128::from(bm.two_buffer_cost_query),r,combine].into_iter().max().unwrap();
    compare(&nodes(Some(g as u64),&s,&bm,Some(m as u64),Some(r as u64)),&[combine,query]);
    assert_eq!(const{source_tree_query_planning_control_cost::<()>()},Some(query as u64));
    std::println!("J07C={:?}",const{source_tree_query_planning_control_cost::<()>()});
}
}
