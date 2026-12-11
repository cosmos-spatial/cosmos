//! 封账先于最终成功裁决；实际 seal 错误有明确优先级。

use core::cmp::Ordering;
use cosmos_foundation::{CancellationToken,Result};
use cosmos_runtime::ResourceLedger;
use crate::common::observe;
use super::host::Out;

/// 保持既有业务 Err；仅成功业务在最后观察取消。
/// O(1) 时间/空间，无申请或新借用依赖，返回只含标量/错误；
/// 不改变生产 compare 最后一步不加尾观察的合同。
pub(super) fn decide(business: Result<Ordering>, cancel: CancellationToken<'_>) -> Result<Ordering> {
    match business {
        Err(error) => Err(error),
        Ok(order) => {
            let observed = observe(cancel);
            match observed { Ok(()) => Ok(order), Err(error) => Err(error) }
        }
    }
}

/// 实际 seal 后无论成败均取真实快照，失败返回其实际 IIV，不观察取消。
/// 正常前件：所有视图/Loan/owner已结束，实际归还后退账，Open/U=E/P0。
/// seal 成功才 decide；失败快照可为 Open，不冒称清理已经完成。
/// O(1) 控制时间/空间，无申请、回调或所有权逃逸；ledger 活到快照完成。
pub(in crate::contract) fn finish(ledger: &ResourceLedger, business: Result<Ordering>, cancel: CancellationToken<'_>) -> Out {
    let sealed = ledger.seal();
    let snapshot = ledger.snapshot();
    match sealed {
        Err(error) => (Err(error),snapshot),
        Ok(()) => {
            let final_result = decide(business,cancel);
            (final_result,snapshot)
        }
    }
}
