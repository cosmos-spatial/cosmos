//! 真实crate外依赖仅使用根导出，在const中完成五字段读取及最终合成。

use cosmos_index::{U64SchemaSupportCosts, u64_schema_support_costs};

struct VertexKind;
struct EdgeKind { _payload: [u64; 17] }

const SUPPORT: U64SchemaSupportCosts = match u64_schema_support_costs::<VertexKind,EdgeKind>() {
    Some(costs) => costs,
    None => panic!("该实际类型组合的支持成本必须可表示"),
};
const FIELDS: [u64;5] = [SUPPORT.scalar,SUPPORT.domain,SUPPORT.layout,SUPPORT.loan,SUPPORT.two_buffer_cost_query];

// 仅验证const消费与受检父帧组合。合成父帧8不是生产入口的准入或认证凭据。
const FINAL_TEST_QUOTE: u64 = {
    let mut peak = 0;
    let mut index = 0;
    while index < FIELDS.len() {
        if FIELDS[index] > peak { peak = FIELDS[index]; }
        index += 1;
    }
    match peak.checked_add(8) { Some(value) => value, None => panic!("合成父帧不能溢出") }
};

#[test]
fn external_const_consumer_reads_five_fields_and_preserves_direct_old_quotes() {
    // 运行期仅读已经在const中形成的最终值；字段正确性由内部独立u128另证。
    assert!(FIELDS.into_iter().all(|value|value > 0));
    assert_eq!(FINAL_TEST_QUOTE,FIELDS.into_iter().max().unwrap()+8);
    assert_eq!(cosmos_index::u64_index_control_cost::<VertexKind>().unwrap(),1604);
    assert_eq!(cosmos_index::permutation_control_cost::<VertexKind>().unwrap(),2290);
    assert_eq!(cosmos_index::relation_control_cost::<VertexKind,EdgeKind>().unwrap(),750);
    assert_eq!(cosmos_index::u64_property_control_cost::<VertexKind>().unwrap(),2831);
    std::println!("crate外const字段={FIELDS:?}; 合成最终费用={FINAL_TEST_QUOTE}; 旧值=1604/2290/750/2831");
}
