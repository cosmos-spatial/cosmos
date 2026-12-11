//! G0 同一门槛夹具直接接实际私有 quote：必需未知来源不得被已知峰值掩盖。
//! 合成输入只验证私有聚合接缝，不表示实际费用测量或完整来源形成。

extern crate std;

use crate::cost::arithmetic;

const MISSING: Option<u64> = arithmetic::sum(&[
    (1, Some(u64::MAX)),
    (1, Some(1)),
]);
const CLEAN: [Option<u64>; 6] = [
    Some(u64::MAX), Some(0), Some(0), Some(0), Some(0), Some(0),
];
const REQUIRED_UNKNOWN: [Option<u64>; 6] = [
    Some(u64::MAX), Some(0), MISSING, Some(0), Some(0), Some(0),
];

/// 实际 G0 私有聚合接缝，保持 RED 的同一输入与预期。
///
/// 输入为 G0 顺序的六项合成来源，输出为严格峰值或 None；无外部状态。
/// 仅在 const 中求值，固定六项时间及额外空间均为 O(1)，无生命周期或并发共享。
/// 第三项为 Q_common_to_u64 注入槽；未知始终传递给正常生产使用的 quote。
const fn subject(terms: [Option<u64>; 6]) -> Option<u64> {
    super::quote(terms[0], terms[1], terms[2], terms[3], terms[4], terms[5])
}

const CLEAN_RESULT: Option<u64> = subject(CLEAN);
const REQUIRED_UNKNOWN_RESULT: Option<u64> = subject(REQUIRED_UNKNOWN);

#[test]
fn required_source_must_not_be_hidden_by_known_peak() {
    assert_eq!(MISSING, None, "夹具前件：真实 sum(MAX+1) 必须返回 None");
    assert_eq!(CLEAN_RESULT, Some(u64::MAX), "夹具前件：正常六项必须保留已知峰值");
    std::println!("READY tree-preflight-required-source");
    std::io::Write::flush(&mut std::io::stdout()).expect("夹具前件：READY 刷新失败");
    assert_eq!(
        REQUIRED_UNKNOWN_RESULT,
        None,
        "必需静态来源为 None 时不得返回已知峰值",
    );
}
