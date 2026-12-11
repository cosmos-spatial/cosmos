use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use crate::common::{observe, read64};

/// 构造器与确定性取消验证共用的生产步骤；前件为两实际切片等长。
///
/// cursor 之前的两端点均已证在 [0,n)，每项两个端点均合法后才推进 cursor。
/// 取消先于任何扫描，失败保留准确已证前缀，非法内部 cursor 返回 IIV。
/// 处理至多 256 项，O(1) 时间/控制空间；固定工作界不代表固定物理时延。
/// 仅读输入并独占写 cursor，无分配、回调或共享可变状态。
pub(super) fn source_step(n: u64, sources: &[u64], targets: &[u64], cursor: &mut usize, cancel: CancellationToken<'_>) -> Result<bool> {
    let observed = observe(cancel);
    observed?;
    let count = sources.len();
    let mut at = *cursor;
    let mut invalid = at > count;
    if invalid { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    let remaining = count - at;
    let long_chunk = remaining > 256;
    let chunk = if long_chunk { 256 } else { remaining };
    let end = at + chunk;
    let mut active = at < end;
    while active {
        let mut numeric = read64(sources, at);
        let source = numeric?;
        numeric = read64(targets, at);
        let target = numeric?;
        invalid = source >= n;
        if invalid { return Err(Error::new(ErrorCode::CandidateRejected)); }
        invalid = target >= n;
        if invalid { return Err(Error::new(ErrorCode::CandidateRejected)); }
        at += 1;
        *cursor = at;
        active = at < end;
    }
    let complete = at == count;
    Ok(complete)
}
