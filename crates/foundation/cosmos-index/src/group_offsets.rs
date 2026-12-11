use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_memory::LoanBuffer;
use crate::SortedIndices;
use crate::u64_common::{checked_count_plus_one, observe, to_u64, to_usize};

/// 返回恰好覆盖排序域的最大等键组边界，首0末n；空输入仅[0]。
///
/// 容量按n+1保守预检，取消优先于容量拒绝，预检失败原槽保持。工作中失败
/// 保留准确前缀，重试重建；成功借用排序视图与输出槽，禁止冲突修改。
/// 精确u64键，时间O(n)/额外空间O(1)，预备输出容量n+1，无申请/回调。
pub fn group_offsets<'g, 'm: 'g, K>(sorted: &'g SortedIndices<'_, '_, '_, K>, out: &'g mut LoanBuffer<'m, u64>, cancel: CancellationToken<'_>) -> Result<&'g [u64]> {
    let mut operation = observe(cancel); operation?;
    let n = sorted.order.len();
    let mut count = to_u64(n);
    let n64 = count?;
    count = checked_count_plus_one(n64);
    let needed64 = count?;
    let converted = to_usize(needed64);
    let needed = converted?;
    if out.capacity() < needed { return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)); }
    operation = out.truncate(0); operation?;
    operation = out.append(0); operation?;
    let mut next = 1;
    let mut completed = n == 0;
    while !completed {
        let step = group_step(sorted, out, &mut next, cancel);
        completed = step?;
    }
    let final_slice = out.as_slice();
    Ok(final_slice)
}

/// 至多比较256对相邻键，最后n为固定额外一步；O(256)/O(1)。
/// 私有前件1<=*next<=n且out已含0及已确认的组边界，预检容量>=n+1。
/// next只随已完成比较前进；取消不改变现有边界，完整消费才追加末端n。
pub(crate) fn group_step<K>(sorted: &SortedIndices<'_, '_, '_, K>, out: &mut LoanBuffer<'_, u64>, next: &mut usize, cancel: CancellationToken<'_>) -> Result<bool> {
    observe(cancel)?;
    let end = *next + 256.min(sorted.order.len() - *next);
    let mut at = *next;
    while at < end {
        let previous_read = sorted.key_at_rank(at - 1);
        let previous_key = previous_read?;
        let current_read = sorted.key_at_rank(at);
        let current_key = current_read?;
        if previous_key != current_key {
            let converted = to_u64(at);
            let boundary = converted?;
            let appended = out.append(boundary);
            appended?;
        }
        at += 1;
        *next = at;
    }
    if *next == sorted.order.len() {
        let converted = to_u64(*next);
        let boundary = converted?;
        let appended = out.append(boundary);
        appended?;
        Ok(true)
    } else { Ok(false) }
}
