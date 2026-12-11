use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_memory::LoanBuffer;
use crate::{Domain, PermutationView};
use crate::u64_common::{observe, to_usize};
use super::{U64PropertyView, step::migrate_step};

/// 按已完整检查的新到旧排列形成新版本，成功满足a_new[j]=a_old[p[j]]。
///
/// 顺序为入口取消、实际双域、旧新域不同、长度换算及输出容量，再清空输出
/// 和256项步进。前述预检失败保持原输出；工作后取消/错误保留准确完成前缀，
/// 不交付成功视图，重试重新完整构建。空输入也核身份且拒绝同域；域错误为
/// ContractMismatch，容量不可表示为表示容量错误，已证私有前件破坏为IIV。
///
/// n为源长，时间O(n)、算法额外空间O(1)，需完整n个u64输出容量。无递归、
/// 分配、回调或共享写；源与映射全程只读，0/MAX精确保留。成功结果只借
/// actual_new_domain和output，不再借旧源或映射表。调用者仍须保证目标域
/// 是真实业务载体；本函数不认证该选择，也不签发Checker或已发布资格。
pub fn migrate_u64_property<'n, 'o, 'b, K>(
    source: &U64PropertyView<'_, '_, K>, actual_new_domain: &'n Domain<K>,
    map: &PermutationView<'_, '_, '_, '_, K>, output: &'o mut LoanBuffer<'b, u64>,
    cancel: CancellationToken<'_>,
) -> Result<U64PropertyView<'n, 'o, K>> where 'b: 'o {
    let mut operation = observe(cancel);
    operation?;
    let old_domain = source.domain;
    operation = map.check_domains(old_domain, actual_new_domain); operation?;
    let mut invalid = core::ptr::eq(old_domain, actual_new_domain);
    if invalid { return Err(Error::new(ErrorCode::ContractMismatch)); }
    let n64 = source.len();
    let converted = to_usize(n64);
    let count = converted?;
    let capacity = output.capacity();
    invalid = capacity < count;
    if invalid { return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)); }
    operation = output.truncate(0); operation?;
    loop {
        let step = migrate_step(source, actual_new_domain, map, count, output, cancel);
        let complete = step?;
        if complete { break; }
    }
    let values = output.as_slice();
    let assembled = U64PropertyView { domain: actual_new_domain, values };
    Ok(assembled)
}
