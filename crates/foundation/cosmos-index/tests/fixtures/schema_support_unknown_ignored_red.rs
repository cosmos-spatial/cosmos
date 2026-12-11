#![forbid(unsafe_code)]

//! 隔离 RED：故意忽略非主导未知项，暴露成本投影错误地产生 Some 的行为。

/// 仅供反例观察的完整初始化记录；各数值为合成输入，不是生产成本或准入凭据。
#[derive(Debug, PartialEq, Eq)]
struct FixtureSupportCosts {
    scalar: u64,
    domain: u64,
    layout: u64,
    loan: u64,
    two_buffer_cost_query: u64,
}

/// 故意忽略 scalar 候选中的 None，仍构成完整的 Some 记录。
///
/// 输入是三个完整初始化的 Option<u64>；Some 表示已知候选，None 表示
/// 该候选无法给出可表示上界。此替身错误地只比较已知项，不能满足任何
/// 子结果 None 都使整个投影返回 None 的合同。其他四字段使用固定合成值。
/// 时间 O(n)、附加空间 O(1)，其中 n=3；无分配、输入修改、借用逃逸或
/// 共享状态。全部计算使用安全 Rust，可在 const 中求值；不接入生产接口。
const fn aggregate_ignoring_unknown(scalar_candidates: [Option<u64>; 3]) -> Option<FixtureSupportCosts> {
    let mut scalar = 0;
    let mut index = 0;
    while index < scalar_candidates.len() {
        // 错误方向：未成为已知最大值的 None 被跳过，未知未传播。
        if let Some(candidate) = scalar_candidates[index] {
            if candidate > scalar {
                scalar = candidate;
            }
        }
        index += 1;
    }
    Some(FixtureSupportCosts {
        scalar,
        domain: 7,
        layout: 11,
        loan: 13,
        two_buffer_cost_query: 17,
    })
}

#[test]
fn non_dominant_unknown_must_reject_whole_projection() {
    const ACTUAL: Option<FixtureSupportCosts> = aggregate_ignoring_unknown([Some(96), None, Some(64)]);

    // 预期直接来自“任一子结果 None 必须传播”的合同，不另写聚合器生成。
    assert_eq!(
        ACTUAL,
        None,
        "非主导None必须使整个成本投影返回None；错误替身忽略未知项仍返回Some"
    );
}
