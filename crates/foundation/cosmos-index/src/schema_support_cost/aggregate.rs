//! 实际投影的受检聚合；未知项在任何max前传播，不准被已知主导项遮蔽。

use super::{inputs::Inputs, record::U64SchemaSupportCosts};

/// 对固定非空支持组逐项取值后取max；任一None即None，零为普通已知值。
/// 时间O(N)、附加空间O(1)，N为组内项数；无分配、借用逃逸或共享状态。
/// 实际调用只在const规划中执行，不包含在所返回的低层链报价内。
const fn checked_max<const N: usize>(candidates: [Option<u64>; N]) -> Option<u64> {
    let mut peak = 0;
    let mut index = 0;
    while index < N {
        let candidate = take_cost!(candidates[index]);
        if candidate > peak { peak = candidate; }
        index += 1;
    }
    Some(peak)
}

/// 五字段全受检后才形成记录；未知字段绝不产生部分Some。固定组长下O(1)，
/// 无分配或共享状态；返回记录按值独立，不携带生命周期、owner或准入能力。
pub(super) const fn compute(inputs: Inputs) -> Option<U64SchemaSupportCosts> {
    let scalar = take_cost!(checked_max(inputs.scalar));
    let domain = take_cost!(checked_max(inputs.domain));
    let layout = take_cost!(checked_max(inputs.layout));
    let loan = take_cost!(checked_max(inputs.loan));
    let two_buffer_cost_query = take_cost!(inputs.two_buffer_cost_query);
    Some(U64SchemaSupportCosts { scalar,domain,layout,loan,two_buffer_cost_query })
}
