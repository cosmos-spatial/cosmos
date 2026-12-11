use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_memory::LoanBuffer;
use crate::{Domain, PermutationView};
use crate::u64_common::{observe, to_u64};
use super::U64PropertyView;

/// 生产共用有界步进；前件为双域已核、旧新不同、容量足够及正确已成前缀。
///
/// output.len是唯一持久完成游标，初值k满足每个j<k已有a_old[p[j]]。
/// 每项通过实际新位置、map.to_old和source.read取值，append成功后才推进；
/// 故前缀归纳保持。先观察取消，再核len<=count，每步最多256项，末项后
/// 不迟到轮询。取消保持前缀，私有游标前件破坏为IIV；所有下层原错传播。
/// 时间O(min(256,n-k))、额外空间O(1)，精确整数，不申请、回调或共享写。
pub(super) fn migrate_step<K>(
    source: &U64PropertyView<'_, '_, K>, new_domain: &Domain<K>,
    map: &PermutationView<'_, '_, '_, '_, K>, count: usize,
    output: &mut LoanBuffer<'_, u64>, cancel: CancellationToken<'_>,
) -> Result<bool> {
    let mut operation = observe(cancel);
    operation?;
    let mut at = output.len();
    let invalid = at > count;
    if invalid { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    let remaining = count - at;
    let mut more = remaining > 256;
    let chunk = if more { 256 } else { remaining };
    let end = at + chunk;
    more = at < end;
    while more {
        let converted = to_u64(at);
        let j = converted?;
        let new_position_result = new_domain.position(j);
        let new_position = new_position_result?;
        let old_position_result = map.to_old(new_position);
        let old_position = old_position_result?;
        let read = source.read(old_position);
        let value = read?;
        operation = output.append(value); operation?;
        // at<end<=count，且append已增加唯一持久游标，故此加法不溢出。
        at += 1;
        more = at < end;
    }
    let finished = at == count;
    Ok(finished)
}
