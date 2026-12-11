//! 同一门槛夹具现接真实私有 quote：必需 JO 未知不得被已知峰值掩盖。
//! 九项均为私有聚合接缝的合成输入，不表示实际平台费用。

extern crate std;

use crate::renumbered_graph::cost::arithmetic::sum;
use std::io::Write;

const MISSING: Option<u64> = sum(&[(1, Some(u64::MAX)), (1, Some(1))]);
const CLEAN: [Option<u64>; 9] = [
    Some(u64::MAX), Some(0), Some(0), Some(0), Some(0),
    Some(0), Some(0), Some(0), Some(0),
];
const REQUIRED_UNKNOWN: [Option<u64>; 9] = [
    Some(u64::MAX), Some(0), Some(0), Some(0), Some(0),
    Some(0), MISSING, Some(0), Some(0),
];

/// 正常生产私有聚合接缝；输入槽序为 scalar、Qlayout、Qalloc、J06A、JV、JE、JO、JR、JG。
///
/// 直接使用正常出口实际消费的 quote，所有未知严格传播。
/// 输出是完整 Option，固定九项时间和额外空间均为 O(1)；无借用、分配、共享状态或并发影响。
/// 仅在 const 中求值；RED 的吞未知错误模型已退休。
const fn subject(terms: [Option<u64>; 9]) -> Option<u64> {
    super::quote(terms)
}

const CLEAN_RESULT: Option<u64> = subject(CLEAN);
const REQUIRED_UNKNOWN_RESULT: Option<u64> = subject(REQUIRED_UNKNOWN);

#[test]
fn required_query_source_must_not_be_hidden_by_known_peak() {
    assert_eq!(MISSING, None, "GRAPH_PREFLIGHT_SETUP_MISSING：真实 sum(MAX,1) 必须返回 None");
    assert_eq!(CLEAN_RESULT, Some(u64::MAX), "GRAPH_PREFLIGHT_SETUP_CLEAN：正常九槽必须保留已知峰值");
    let mut output = std::io::stdout().lock();
    writeln!(output, "GRAPH_PREFLIGHT_READY required_slot=JO missing=sum(MAX,1) clean=Some(MAX) expected=None")
        .and_then(|()| output.flush())
        .expect("GRAPH_PREFLIGHT_SETUP_OUTPUT：READY输出或刷新失败");
    assert_eq!(
        REQUIRED_UNKNOWN_RESULT,
        None,
        "GRAPH_PREFLIGHT_TARGET_REQUIRED_NONE：必需查询来源为None时不得返回已知峰值",
    );
}
