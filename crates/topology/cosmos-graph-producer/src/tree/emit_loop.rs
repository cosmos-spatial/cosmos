use cosmos_foundation::{CancellationToken, Result};
use cosmos_memory::LoanBuffer;
use super::emit_step::emit_step;

/// 串行执行同一有界步进，Loan.len 是唯一持久进度，不保存平行 cursor。
///
/// 前件由 build 的实际布局及 truncate(0) 建立，且容量足够；后续前缀只由
/// 成功 step 追加。任一取消/失败立即终止当前调用，不换 token 续跑旧调用。
/// 成功初始化恰 needed 字；O(needed) 时间/O(1)控制，无分配、重入或共享写入。
pub(super) fn emit_loop(nodes: usize, needed: usize, output: &mut LoanBuffer<'_, u64>, token: CancellationToken<'_>) -> Result<()> {
    loop {
        let stepped = emit_step(nodes, needed, output, token);
        let complete = stepped?;
        if complete { return Ok(()); }
    }
}
