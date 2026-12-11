//! 逐完整槽的独立u128参考，以及实际共享查询聚合的失败/边界合同。

extern crate std;

use cosmos_memory::{shared_attach_query_planning_control_cost, shared_query_planning_control_cost};
use super::{aggregate::aggregate, inputs, query::shared_result_query_planning_control_cost};

mod reference;
mod checked;

#[test]
fn independent_u128_shared_result_query_frames_and_const_projection() {
    const SYNTHETIC_TWO_BUFFER_QUERY: u64 = 777;
    const ACTUAL: Option<u64> = shared_result_query_planning_control_cost(Some(SYNTHETIC_TWO_BUFFER_QUERY));
    let attach = shared_attach_query_planning_control_cost().unwrap();
    let read = shared_query_planning_control_cost().unwrap();
    let expected = reference::build(SYNTHETIC_TWO_BUFFER_QUERY, attach, read);
    let input = inputs::inputs(Some(SYNTHETIC_TWO_BUFFER_QUERY), Some(attach), Some(read));
    for (index, ((name, expected_slot), (count, value))) in
        expected.slots.iter().zip(input.held).enumerate()
    {
        let actual = u128::from(count) * u128::from(value.unwrap());
        assert_eq!(actual, *expected_slot, "完整父槽{index}:{name}");
        std::println!("shared_result_query.{name}={actual}");
    }
    assert_eq!(ACTUAL.map(u128::from), Some(expected.total));
    assert_eq!(aggregate(input).map(u128::from), Some(expected.total));
    // 合成外部费用只测数值传递，不声称满足真实Q03B来源前件。
    for two_buffer in [0, 50_000] {
        let expected = reference::build(two_buffer, attach, read);
        assert_eq!(shared_result_query_planning_control_cost(Some(two_buffer)).map(u128::from), Some(expected.total));
    }
    std::println!("shared_result_query parent={} Q_attach={attach} Q_read={read} synthetic_Q03B={SYNTHETIC_TWO_BUFFER_QUERY} total={}", expected.parent, expected.total);
}
