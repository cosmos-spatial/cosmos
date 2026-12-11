//! crate外实际const消费；合成Q03B只验证传递，不声明真实消费者来源或准入。

use cosmos_runtime::shared_result_query_planning_control_cost;

const SYNTHETIC_TWO_BUFFER_QUERY: Option<u64> = Some(777);
const QUERY: Option<u64> = shared_result_query_planning_control_cost(SYNTHETIC_TWO_BUFFER_QUERY);
const UNKNOWN_QUERY: Option<u64> = shared_result_query_planning_control_cost(None);

#[test]
fn external_shared_result_query_const_consumer_preserves_unknown() {
    let query = QUERY.expect("本机合成输入的完整执行报价可表示");
    assert!(query > 777);
    assert_eq!(UNKNOWN_QUERY, None);
    std::println!("crate外const synthetic_Q03B=777 shared_result_query={query}; unknown=None");
}
