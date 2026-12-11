use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_memory::LoanBuffer;
use crate::{SortedIndices, U64KeySource};
use crate::merge_cursor::MergeCursor;
use crate::u64_common::{observe, read_u64, to_u64, to_usize};

/// 用两个预备loan稳定排序全部整数键，只返回完整全排列、有序且稳定的视图。
///
/// 入口取消先于容量拒绝；预检失败两槽保持。工作开始后失败保留准确已初始化
/// 前缀且不返回成功视图，重试重新建立identity。等键取左，未写尾部绝不读取。
/// 设n为键数，最坏时间O(n log n)、工作空间2n个u64，无申请/回调/unsafe。
/// 返回视图期间来源不可移动、两loan不可修改或冻结；取消每步至多256项工作。
pub fn stable_sort<'s, 'a, 'w, 'bp, 'bq, K>(
    source: &'s U64KeySource<'a, K>,
    p: &'w mut LoanBuffer<'bp, u64>,
    q: &'w mut LoanBuffer<'bq, u64>,
    cancel: CancellationToken<'_>,
) -> Result<SortedIndices<'s, 'a, 'w, K>>
where 'a: 's, 'bp: 'w, 'bq: 'w {
    let mut operation = observe(cancel);
    operation?;
    let n64 = source.len();
    let converted = to_usize(n64);
    let n = converted?;
    let p_capacity = p.capacity();
    let q_capacity = q.capacity();
    if p_capacity < n || q_capacity < n {
        return Err(Error::new(ErrorCode::RepresentationCapacityExceeded));
    }
    operation = p.truncate(0); operation?;
    operation = q.truncate(0); operation?;
    let mut finished = false;
    while !finished {
        let step = identity_step(p, n, cancel);
        finished = step?;
    }
    let mut current_is_p = true;
    let mut width = 1;
    while width < n {
        operation = if current_is_p {
            merge_pass(source, p, q, width, cancel)
        } else {
            merge_pass(source, q, p, width, cancel)
        };
        operation?;
        current_is_p = !current_is_p;
        width = if width >= n - width { n } else { width + width };
    }
    let final_slice = if current_is_p { p.as_slice() } else { q.as_slice() };
    let assembled = SortedIndices { source, order: final_slice };
    Ok(assembled)
}

/// 追加至多256个identity位置；仅完成全部n项才返回true，O(256)/O(1)。
/// 私有前件out.len()<=n<=capacity；入口取消不写入，成功后前缀恰为[0,len)。
pub(crate) fn identity_step(out: &mut LoanBuffer<'_, u64>, n: usize, cancel: CancellationToken<'_>) -> Result<bool> {
    observe(cancel)?;
    let start = out.len();
    let end = start + 256.min(n - start);
    let mut index = start;
    while index < end {
        let converted = to_u64(index);
        let value = converted?;
        let appended = out.append(value);
        appended?;
        index += 1;
    }
    Ok(end == n)
}

/// 逐对归并完整一轮；只有整轮成功后调用者才交换角色，O(n)/O(1)。
/// 私有前件width>0、from为完整稳定有序runs、目标容量>=from.len；
/// 独占目标与共享来源不别名，失败只留下准确已初始化目标前缀。
pub(crate) fn merge_pass<K>(source: &U64KeySource<'_, K>, from: &LoanBuffer<'_, u64>, to: &mut LoanBuffer<'_, u64>, width: usize, cancel: CancellationToken<'_>) -> Result<()> {
    observe(cancel)?;
    let input = from.as_slice();
    let n = input.len();
    let truncated = to.truncate(0);
    truncated?;
    let mut start = 0;
    while start < n {
        let mid = start + width.min(n - start);
        let end = mid + width.min(n - mid);
        let mut cursor = MergeCursor { left: start, left_end: mid, right: mid, right_end: end };
        let mut finished = false;
        while !finished {
            let step = merge_chunk(source, input, to, &mut cursor, cancel);
            finished = step?;
        }
        start = end;
    }
    Ok(())
}

/// 合并一对run的至多256项；等值取左是稳定性归纳的关键，O(256)/O(1)。
/// cursor只前进，目标始终为精确前缀；私有调用者保证run边界在from内。
/// 两run各自稳定有序且from的每项为source范围内原位置；目标剩余容量
/// 足够合并剩余项。入口取消保持cursor和目标，非取消错误不形成视图。
pub(crate) fn merge_chunk<K>(source: &U64KeySource<'_, K>, from: &[u64], to: &mut LoanBuffer<'_, u64>, cursor: &mut MergeCursor, cancel: CancellationToken<'_>) -> Result<bool> {
    observe(cancel)?;
    let mut emitted = 0usize;
    while emitted < 256 && (cursor.left < cursor.left_end || cursor.right < cursor.right_end) {
        let take_left;
        let selected;
        if cursor.left == cursor.left_end {
            let right_read = read_u64(from, cursor.right);
            let right_index = right_read?;
            take_left = false;
            selected = right_index;
        } else if cursor.right == cursor.right_end {
            let left_read = read_u64(from, cursor.left);
            let left_index = left_read?;
            take_left = true;
            selected = left_index;
        } else {
            let mut left_read = read_u64(from, cursor.left);
            let left_index = left_read?;
            left_read = source.key_raw(left_index);
            let left_key = left_read?;
            let mut right_read = read_u64(from, cursor.right);
            let right_index = right_read?;
            right_read = source.key_raw(right_index);
            let right_key = right_read?;
            take_left = left_key <= right_key;
            selected = if take_left { left_index } else { right_index };
        }
        if take_left { cursor.left += 1; } else { cursor.right += 1; }
        let appended = to.append(selected);
        appended?;
        emitted += 1;
    }
    Ok(cursor.left == cursor.left_end && cursor.right == cursor.right_end)
}
