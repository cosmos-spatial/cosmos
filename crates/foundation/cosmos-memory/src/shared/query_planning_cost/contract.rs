//! 按参数/局部/完整返回独立重建节点，并覆盖真实最终聚合的全部失败义务。

use super::{leaves,query,sum};

mod reference;
mod checked;
mod support;

#[test]
fn independent_u128_every_shared_query_planning_node_matches_actual_frames() {
    let expected = reference::build();
    let leaf = leaves::compute();
    let iteration = sum::compute(&leaf);
    let actual = [
        ("error",leaf.error),("capacity",leaf.capacity),("size_of",leaf.size_of),
        // TryFrom/Result::ok 的直接节点断言随生产 owner 迁至 base；完整转换仍核。
        ("base_convert",leaf.base_convert),
        ("native_add",leaf.native_add),("native_mul",leaf.native_mul),
        ("base_add",leaf.base_add),("base_mul",leaf.base_mul),("ok_or_else",leaf.ok_or_else),
        ("size",leaf.size),("into_iter",iteration.into_iter),("next",iteration.next),
        ("sum",iteration.total),("query",query::shared_query_planning_control_cost()),
    ];
    for (name,value) in actual {
        assert_eq!(value.map(u128::from),Some(expected[name]),"独立共享查询执行节点{name}");
        std::println!("shared_query_planning.{name}={}",expected[name]);
    }
}
