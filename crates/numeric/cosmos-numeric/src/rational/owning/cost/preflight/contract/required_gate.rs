//! 同一隔离夹具的 GREEN 接续：仅以真实 project 替换错误适配器。

use std::io::{self, Write};

/// 严格保留三个存在性后调用实际私有 project，完整报价仅映射回存在性。
/// 固定 held/called 是合法人工组合，不冒称真实业务报价；时间、空间 O(1)。
fn required_adapter(required: [Option<()>; 3]) -> Option<()> {
    let first = match required[0] { Some(()) => Some(0), None => None };
    let second = match required[1] { Some(()) => Some(0), None => None };
    let third = match required[2] { Some(()) => Some(0), None => None };
    match super::super::project(
        [first, second, third],
        [Some(10), Some(20), Some(30)],
        [Some(2), Some(3), Some(4), Some(5), Some(6), Some(7), Some(8)],
    ) {
        Some(_) => Some(()),
        None => None,
    }
}

/// 前件保留独立失败身份，来源或正控制失效不能冒充门槛行为。
fn require_setup(condition: bool, detail: &str) {
    if !condition { panic!("NP_RED_01_SETUP_ERROR: {detail}"); }
}

#[test]
fn required_gate_unknown_must_reject() {
    let normal = crate::cost::arithmetic::frame(&[(1, Some(u64::MAX - 1)), (1, Some(1))], &[]);
    let overflow = crate::cost::arithmetic::frame(&[(1, Some(u64::MAX)), (1, Some(1))], &[]);
    require_setup((u64::MAX - 1) as u128 + 1 == u64::MAX as u128, "正常和的独立宽整数前件");
    require_setup(u64::MAX as u128 + 1 > u64::MAX as u128, "溢出的独立宽整数前件");
    require_setup(normal == Some(u64::MAX), "真实 frame 的最大合法和");
    require_setup(overflow.is_none(), "真实 frame 的一单位溢出");

    let normal_support = match normal { Some(_) => Some(()), None => None };
    let unknown_support = match overflow { Some(_) => Some(()), None => None };
    let normal_required = [normal_support, normal_support, normal_support];
    let unknown_required = [normal_support, unknown_support, normal_support];
    require_setup(required_adapter(normal_required) == Some(()), "正常三门槛正控制");
    require_setup(
        crate::cost::arithmetic::frame(&[(0, normal), (0, overflow), (0, normal)], &[]).is_none(),
        "未抹除 None 的真实零系数 frame 必须拒绝",
    );

    let mut output = io::stdout().lock();
    output.write_all(b"NP_RED_01_READY\n")
        .unwrap_or_else(|error| panic!("NP_RED_01_OUTPUT_ERROR: {error}"));
    output.flush().unwrap_or_else(|error| panic!("NP_RED_01_OUTPUT_ERROR: {error}"));
    drop(output);

    let actual = required_adapter(unknown_required);
    assert_eq!(actual, None, "NP_RED_01_REQUIRED_UNKNOWN");
}
