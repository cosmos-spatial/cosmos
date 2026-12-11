use core::mem::size_of;
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_foundation::checked::{checked_add, checked_mul, checked_sub, checked_usize_to_u64};
use cosmos_index::{Domain, check_relation_structure, prefix_offsets, relation_control_cost};
use cosmos_memory::BufferLayout;
use cosmos_runtime::{BudgetedBuffer, ResourceLedger, resource_entry_control_cost, two_buffer_control_cost};
use super::cost::{Out, outer};

const _: () = assert!(size_of::<&ResourceLedger>() <= size_of::<ResourceLedger>());

/// 真实取得一个 offsets owner/loan，依次生成前缀、完整检查、读取首个出现。
/// 已建立账目及完整费用是前件；失败先结束借用、归还实际块，再由 owner
/// 消费费用。O(n+L)时间/O(1)控制空间，无断言、格式化、复制、回调或注入；
/// 外层所有规划对象继续存活，owner 不作为私造关系或来源资格。
fn run_relation_owned<S,T>(
    source_domain: &Domain<S>, target_domain: &Domain<T>, row_lengths: &[u64], targets: &[u64],
    offsets_layout: BufferLayout<u64>, ledger: &ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<()> {
    let allocation = BudgetedBuffer::try_allocate(ledger,offsets_layout);
    let mut offsets_owner = allocation?;
    let mut loan = offsets_owner.loan();
    let offsets_result = prefix_offsets(row_lengths,&mut loan,cancel);
    let offsets = offsets_result?;
    let view_result = check_relation_structure(source_domain,target_domain,offsets,targets,cancel);
    let view = view_result?;
    let source_len = view.len();
    let has_source = source_len != 0;
    if has_source {
        let source_position_result = source_domain.position(0);
        let source_position = source_position_result?;
        let mut numeric_result = view.target_count(source_position);
        let count = numeric_result?;
        let has_target = count != 0;
        if has_target {
            let target_position_result = view.target_at(source_position,0);
            let target_position = target_position_result?;
            numeric_result = target_domain.resolve(target_position);
            let resolved = numeric_result?;
            let _ = resolved;
        }
    }
    Ok(())
}

/// 从两个实际外借输入完成全部 O(1) 规划，建账、运行并在业务失败后仍封账。
///
/// 规划/new失败为外Err；helper成功或受控错误均先退出实际owner，再seal。
/// seal失败传播IIV，不发布成功回收；成功封账后返回内层业务Result和快照。
/// shortfall仅测试预算边界，0全覆盖、1令实际申请不足；不是生产预算接口。
/// O(n+L)时间、一个完整 n+1 u64 动态块及固定控制；两输入分别计B，平台
/// 栈/spill和OS/CRT共享内部成本另核。取消由prefix/check观察，预算可先失败。
pub fn relation_round_trip<S,T>(
    row_lengths: &[u64], targets: &[u64], target_len: u64, reserve_shortfall: u64,
    cancel: CancellationToken<'_>,
) -> Result<Out> {
    let size_error = Error::new(ErrorCode::RepresentationCapacityExceeded);
    let row_len = row_lengths.len();
    let target_count = targets.len();
    let mut checked = checked_usize_to_u64(row_len);
    let mut numeric = checked.ok_or(size_error);
    let n = numeric?;
    checked = checked_usize_to_u64(target_count); numeric = checked.ok_or(size_error);
    let total = numeric?;
    let source_domain = Domain::<S>::new(n);
    let target_domain = Domain::<T>::new(target_len);
    checked = checked_add(n,1); numeric = checked.ok_or(size_error);
    let needed64 = numeric?;
    let layout_result = BufferLayout::<u64>::for_capacity(needed64);
    let offsets_layout = layout_result?;
    let element_size = size_of::<u64>();
    checked = checked_usize_to_u64(element_size); numeric = checked.ok_or(size_error);
    let element_bytes = numeric?;
    checked = checked_mul(n,element_bytes); numeric = checked.ok_or(size_error);
    let row_bytes = numeric?;
    checked = checked_mul(total,element_bytes); numeric = checked.ok_or(size_error);
    let target_bytes = numeric?;
    checked = checked_add(row_bytes,target_bytes); numeric = checked.ok_or(size_error);
    let borrowed = numeric?;
    numeric = two_buffer_control_cost::<u64>();
    let e64 = numeric?;
    numeric = resource_entry_control_cost::<u64>();
    let c03e = numeric?;
    numeric = relation_control_cost::<S,T>();
    let c05c1 = numeric?;
    checked = const { outer::<S,T>() }; numeric = checked.ok_or(size_error);
    let c_outer = numeric?;
    checked = checked_mul(e64,2); numeric = checked.ok_or(size_error);
    let twice_e64 = numeric?;
    checked = checked_add(twice_e64,c03e); numeric = checked.ok_or(size_error);
    let mut control = numeric?;
    checked = checked_add(control,c05c1); numeric = checked.ok_or(size_error); control = numeric?;
    checked = checked_add(control,c_outer); numeric = checked.ok_or(size_error); control = numeric?;
    let payload = offsets_layout.allocation_bytes();
    checked = checked_add(borrowed,control); numeric = checked.ok_or(size_error);
    let subtotal = numeric?;
    checked = checked_add(subtotal,payload); numeric = checked.ok_or(size_error);
    let limit = numeric?;
    checked = checked_sub(limit,reserve_shortfall); numeric = checked.ok_or(size_error);
    let reserved = numeric?;
    let ledger_result = ResourceLedger::new(borrowed,control,reserved,limit);
    let ledger = ledger_result?;
    let run_result = run_relation_owned(&source_domain,&target_domain,row_lengths,targets,offsets_layout,&ledger,cancel);
    let seal_result = ledger.seal();
    seal_result?;
    let snapshot = ledger.snapshot();
    let assembled = (run_result,snapshot);
    Ok(assembled)
}
