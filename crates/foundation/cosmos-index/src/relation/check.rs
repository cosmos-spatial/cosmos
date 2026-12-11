use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use crate::Domain;
use crate::u64_common::{checked_count_plus_one, observe, read_u64, to_u64, to_usize};
use super::{RelationView, offsets_step::offsets_step, targets_step::targets_step};

/// 完整检查两实际域上的 offsets＋targets，并在全部通过后借出只读关系视图。
///
/// 顺序为入口取消、受检 n+1/机器长度、表长/首尾、全部边界及目标值。
/// offsets 恰有 n+1 项、首0、末L、单调不降且不超过L；每个target<m。
/// 空行、重复、未覆盖和自关系均合法，保持出现顺序，不解释删除许可。
/// 尺寸不可表示为表示容量错误；结构错误为候选拒绝；取消不返回视图。
///
/// 输入全程只读，成功视图借住两域及两表；不证明裸表业务来源真实。
/// 时间 O(n+L)、额外空间 O(1)，每步至多256项，无分配、回调、unsafe
/// 或共享写；末步成功后不追加取消轮询，已确认错误不被迟到取消覆盖。
pub fn check_relation_structure<'s, 't, 'o, 'a, S, T>(
    source_domain: &'s Domain<S>, target_domain: &'t Domain<T>,
    offsets: &'o [u64], targets: &'a [u64], cancel: CancellationToken<'_>,
) -> Result<RelationView<'s, 't, 'o, 'a, S, T>> {
    let operation = observe(cancel); operation?;
    let n = source_domain.len();
    let m = target_domain.len();
    let counted = checked_count_plus_one(n);
    let needed64 = counted?;
    let converted = to_usize(needed64);
    let needed = converted?;
    let target_count = targets.len();
    let total_result = to_u64(target_count);
    let total = total_result?;
    let offset_len = offsets.len();
    let mut invalid = offset_len != needed;
    if invalid { return Err(Error::new(ErrorCode::CandidateRejected)); }
    let mut read = read_u64(offsets, 0);
    let first = read?;
    invalid = first != 0;
    if invalid { return Err(Error::new(ErrorCode::CandidateRejected)); }
    let last_index = offset_len - 1;
    read = read_u64(offsets, last_index);
    let last = read?;
    invalid = last != total;
    if invalid { return Err(Error::new(ErrorCode::CandidateRejected)); }
    let mut previous = first;
    let mut offset_next = 1;
    let mut target_next = 0;
    let mut offset_finished = offset_next == offset_len;
    let mut target_finished = target_next == target_count;
    let mut step;
    while !offset_finished {
        step = offsets_step(offsets, total, &mut offset_next, &mut previous, cancel);
        offset_finished = step?;
    }
    while !target_finished {
        step = targets_step(targets, m, &mut target_next, cancel);
        target_finished = step?;
    }
    let assembled = RelationView { source_domain, target_domain, offsets, targets };
    Ok(assembled)
}
