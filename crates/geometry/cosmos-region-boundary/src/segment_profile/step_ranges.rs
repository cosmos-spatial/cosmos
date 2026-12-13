//! 将按原行程排列的非空、互不重叠整数范围合并为最大的连续步号段。

use super::feasible::{capacity_error, observe, require};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_memory::{BufferLayout, Frozen};
use cosmos_runtime::{BudgetedBuffer, ResourceLedger};

fn pack([a,b]: [u32; 2]) -> u64 { u64::from(a) << 32 | u64::from(b) }

/// @brief 只合并整数域上相邻的两段。连续域的缺口可能没有任何格点。
/// @pre 每项是已核对的原分量的全部非空等分点，端点都是包含的 u32 编号。
/// @post 按首号递增生成冻结候选。高 32 位为首号，低 32 位为尾号，待独立核验。
/// @complexity 两次线性扫描，常数辅助空间，K 个输出词。取消或容量错误直接退出。
pub fn merge_steps<'l>(
    pieces: &[[u32; 2]], ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<BudgetedBuffer<'l, u64, Frozen>> {
    observe(cancel)?;
    let mut count = 0u64;
    let mut last = None;
    for &[a,b] in pieces {
        observe(cancel)?;
        require(a <= b)?;
        if let Some(end) = last { require(a > end)?; }
        if last.is_none_or(|end| u64::from(a) > u64::from(end)+1) {
            count = count.checked_add(1).ok_or_else(capacity_error)?;
        }
        last = Some(b);
    }
    let layout = BufferLayout::for_capacity(count)?;
    let mut buffer = BudgetedBuffer::try_allocate(ledger, layout)?;
    if let Some((&first, rest)) = pieces.split_first() {
        let mut current = first;
        let mut loan = buffer.loan();
        for &next in rest {
            observe(cancel)?;
            if u64::from(current[1])+1 == u64::from(next[0]) {
                current[1] = next[1];
            } else {
                loan.append(pack(current))?;
                current = next;
            }
        }
        loan.append(pack(current))?;
    }
    buffer.freeze(layout.capacity()).map_err(|(error, _)| error)
}
