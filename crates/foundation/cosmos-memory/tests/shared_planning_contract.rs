//! crate外经根导出实际编译const消费；精确费用由crate内独立u128参考核对。

use cosmos_memory::{shared_attach_query_planning_control_cost, shared_control_layout_control_cost};

const ATTACH_QUERY: Option<u64> = shared_attach_query_planning_control_cost();
const CONTROL_LAYOUT: Option<u64> = shared_control_layout_control_cost::<u64>();

#[test]
fn external_shared_attach_and_layout_const_consumers() {
    let attach = ATTACH_QUERY.expect("本机attach执行覆盖可表示");
    let layout = CONTROL_LAYOUT.expect("本机控制布局执行覆盖可表示");
    assert!(attach > 0);
    assert!(layout > 0);
    std::println!("crate外const attach_query={attach} control_layout<u64>={layout}");
}
