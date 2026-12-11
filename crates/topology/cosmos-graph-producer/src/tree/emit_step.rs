use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_memory::LoanBuffer;
use crate::checked;
use super::word::word_at;

/// 先观察取消，再追加至多256个精确字；一次步骤允许跨越两列边界。
///
/// 前件：nodes为真实布局给出的0或奇数N，needed=2N，容量足够，当前前缀
/// 已由本次build或之前成功step建立。没有公开任意nodes/needed入口。
/// at<=needed后 remaining/end 的差和均在界内，逐次追加成功后才推进 at，
/// Loan.len 始终保留准确完成事实；空步也观察取消。失败立即返回，调用者
/// 不得把部分前缀当完整树；新完整build可从truncate0重建。
/// O(min(256,剩余字数))时间/O(1)空间，无动态申请、回调、递归或共享可变状态。
pub(super) fn emit_step(nodes: usize, needed: usize, output: &mut LoanBuffer<'_, u64>, token: CancellationToken<'_>) -> Result<bool> {
    let observed = checked::observe(token);
    observed?;
    let mut at = output.len();
    let invalid = at > needed;
    if invalid { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    let remaining = needed - at;
    let long_chunk = remaining > 256;
    let chunk = if long_chunk { 256 } else { remaining };
    let end = at + chunk;
    let mut active = at < end;
    while active {
        let computed = word_at(nodes, at);
        let value = computed?;
        let appended = output.append(value);
        appended?;
        at = at + 1;
        active = at < end;
    }
    let complete = at == needed;
    Ok(complete)
}
