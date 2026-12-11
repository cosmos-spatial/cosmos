use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_foundation::checked::checked_add;
use cosmos_memory::LoanBuffer;
use crate::u64_common::{checked_count_plus_one, observe, read_u64, to_u64, to_usize};

/// 返回[0,逐项精确前缀和]；允许总和MAX，溢出拒绝且不饱和。
///
/// 入口取消先于n+1容量拒绝，预检失败保持；工作失败保留准确已初始化前缀。
/// 输入只读，结果仅借输出槽；时间O(n)、额外空间O(1)，预备容量n+1。
/// 无申请、回调或共享可变状态；末项成功后不追加取消轮询。
pub fn prefix_offsets<'o, 'm: 'o>(lengths: &[u64], out: &'o mut LoanBuffer<'m, u64>, cancel: CancellationToken<'_>) -> Result<&'o [u64]> {
    let mut operation = observe(cancel); operation?;
    let n = lengths.len();
    let mut count = to_u64(n);
    let n64 = count?;
    count = checked_count_plus_one(n64);
    let needed64 = count?;
    let converted = to_usize(needed64);
    let needed = converted?;
    if out.capacity() < needed { return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)); }
    operation = out.truncate(0); operation?;
    operation = out.append(0); operation?;
    let mut completed = n == 0;
    while !completed {
        let step = prefix_step(lengths, out, cancel);
        completed = step?;
    }
    let final_slice = out.as_slice();
    Ok(final_slice)
}

/// 先检查取消，再逐项先精确加后写入，至多256项，O(256)/O(1)。
/// 私有前件out为以0开头的准确前缀和，1<=len<=lengths.len()+1，
/// capacity>=lengths.len()+1；末项成功后直接返回，不因迟到取消翻转结论。
pub(crate) fn prefix_step(lengths: &[u64], out: &mut LoanBuffer<'_, u64>, cancel: CancellationToken<'_>) -> Result<bool> {
    observe(cancel)?;
    let mut index = out.len() - 1;
    let end = index + 256.min(lengths.len() - index);
    let current_output = out.as_slice();
    let sum_result = read_u64(current_output, index);
    let mut sum = sum_result?;
    while index < end {
        let length_result = read_u64(lengths, index);
        let next_length = length_result?;
        let added = checked_add(sum, next_length);
        let next_sum = match added {
            Some(value) => value,
            None => return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)),
        };
        let appended = out.append(next_sum);
        appended?;
        sum = next_sum;
        index += 1;
    }
    Ok(index == lengths.len())
}
