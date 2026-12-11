//! crate 外真实 const 消费：不向 K 添加 Copy/Clone/'static，也不产生领域权限。
use core::cell::Cell;
use cosmos_graph_producer::owned_source_tree_query_planning_control_cost;
const PLAIN: Option<u64> = owned_source_tree_query_planning_control_cost::<()>();
struct NonCopy(Cell<u8>);
struct Borrowed<'a>(&'a Cell<u8>);
const NON_COPY: Option<u64> = owned_source_tree_query_planning_control_cost::<NonCopy>();
fn borrowed<'a>(_: &'a Cell<u8>) -> Option<u64> { const { owned_source_tree_query_planning_control_cost::<Borrowed<'a>>() } }

#[test]
fn public_support_is_const_consumed_for_three_key_kinds() {
    let cell=Cell::new(7);let marker=NonCopy(Cell::new(11));let borrowed_marker=Borrowed(&cell);
    assert_eq!(marker.0.get(),11);assert_eq!(borrowed_marker.0.get(),7);
    assert!(PLAIN.is_some());assert_eq!(NON_COPY,PLAIN);assert_eq!(borrowed(&cell),PLAIN);
    // 消费者的完整 Option、成功值及返回对象独立计入本测试父，不改变生产支持。
    const PARENT: u64 = (core::mem::size_of::<Option<u64>>() + core::mem::size_of::<u64>()
        + core::mem::size_of::<Option<u64>>()) as u64;
    const COMPOSED: Option<u64> = match PLAIN { Some(value) => value.checked_add(PARENT), None => None };
    assert_eq!(COMPOSED.map(u128::from),Some(u128::from(PLAIN.unwrap())+u128::from(PARENT)));
    std::println!("crate外const={PLAIN:?}; 父={PARENT}; 受检合成={COMPOSED:?}");
}
