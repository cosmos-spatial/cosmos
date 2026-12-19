use super::{CancellationToken, Result, capacity, observe, rejected};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

/// @brief 由严格升序的对象对建立原号到关联行的双向目录。
/// @pre 每行含两个不同的有效原号。回调同步读取同一行序，不保留其借用。
/// @post 偏移表 N+1 项，随后 2K 个行号，每个对象的行号严格递增。
/// @complexity O(N+K) 时间和受账空间，容量、取消或输入错误时不发布。
pub fn incidence<'l>(
    objects: usize, rows: usize, pair: impl Fn(usize) -> [u32; 2],
    ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<BudgetedScratch<'l, u32>> {
    let count = rows.checked_mul(2).ok_or_else(capacity)?;
    u32::try_from(count).map_err(|_| capacity())?;
    let prefix = objects.checked_add(1).ok_or_else(capacity)?;
    let len = prefix.checked_add(count).ok_or_else(capacity)?;
    let mut slots = BudgetedScratch::try_allocate_filled(ledger, len, 0u32, cancel)?;
    let (offsets, indices) = slots.as_mut_slice().split_at_mut(prefix);
    for i in 0..rows {
        observe(cancel)?;
        for id in pair(i) {
            let item = offsets[..objects].get_mut(id as usize).ok_or_else(rejected)?;
            *item = item.checked_add(1).ok_or_else(capacity)?;
        }
    }
    let mut end = 0u32;
    for offset in offsets.iter_mut() {
        observe(cancel)?;
        end = end.checked_add(*offset).ok_or_else(capacity)?;
        *offset = end;
    }
    // 从右向左填入，结束时每个区间的末端恰好退到自身起点。
    for i in (0..rows).rev() {
        observe(cancel)?;
        for id in pair(i) {
            let cursor = offsets[..objects].get_mut(id as usize).ok_or_else(rejected)?;
            *cursor = cursor.checked_sub(1).ok_or_else(rejected)?;
            *indices.get_mut(*cursor as usize).ok_or_else(rejected)? = i as u32;
        }
    }
    Ok(slots)
}
