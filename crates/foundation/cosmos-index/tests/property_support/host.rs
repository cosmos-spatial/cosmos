use core::mem::size_of;
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_foundation::checked::{checked_add, checked_mul, checked_sub, checked_usize_to_u64};
use cosmos_index::{Domain, U64KeySource, migrate_u64_property, u64_property_control_cost};
use cosmos_memory::BufferLayout;
use cosmos_runtime::{BudgetedBuffer, ResourceLedger, resource_entry_control_cost, two_buffer_control_cost};
use super::cost::{Out, outer};

/// 固定取得inverse64、marks8、target64后完整检查、迁移并读取一个实际目标值。
/// 所有规划对象在外层保留；三owner和完整申请Result独立计入H_run。
/// O(n)时间、三块已规划容量；无断言、格式化、注入、再次排序或额外主表。
/// 失败按原错误退出，借用结束及真实存储归还先于退账，再由外层封账。
fn run_property_owned<K>(
    source: &U64KeySource<'_,K>, new_domain: &Domain<K>, order: &[u64],
    layout64: BufferLayout<u64>, layout8: BufferLayout<u8>, ledger: &ResourceLedger,
    cancel: CancellationToken<'_>,
) -> Result<()> {
    let mut allocation64 = BudgetedBuffer::try_allocate(ledger,layout64);
    let mut inverse_owner = allocation64?;
    let allocation8 = BudgetedBuffer::try_allocate(ledger,layout8);
    let mut marks_owner = allocation8?;
    allocation64 = BudgetedBuffer::try_allocate(ledger,layout64);
    let mut target_owner = allocation64?;
    let mut inverse = inverse_owner.loan();
    let marks = marks_owner.loan();
    let mut output = target_owner.loan();
    let source_property = source.scalar_property();
    let map_result = source_property.permutation(new_domain,order,&mut inverse,marks,cancel);
    let map = map_result?;
    let target_result = migrate_u64_property(&source_property,new_domain,&map,&mut output,cancel);
    let target = target_result?;
    let count = target.len();
    let has_value = count != 0;
    if has_value {
        let position_result = new_domain.position(0);
        let position = position_result?;
        let read_result = target.read(position);
        let value = read_result?;
        let _ = value;
    }
    Ok(())
}

/// 从分别声明的真实values/order完成规划、new、业务退出和seal。
///
/// 完整借用计B，三块实际容量另计；控制按E03B/C03E共享查询及完整H_plan/H_run
/// 组成。shortfall仅验证预算边界。规划/new失败外Err；已退出owner的业务失败
/// 内Err，仍执行seal；seal失败外IIV，不伪造成功回收。取消在取得后才由算法
/// 观察，预算可先失败。O(n)时间/O(1)控制空间，平台栈及OS/CRT边界另核。
pub fn property_round_trip<K>(
    values: &[u64], order: &[u64], reserve_shortfall: u64, cancel: CancellationToken<'_>,
) -> Result<Out> {
    let capacity_error = Error::new(ErrorCode::RepresentationCapacityExceeded);
    let source_result = U64KeySource::<K>::new(values);
    let source = source_result?;
    let n = source.len();
    let new_domain = Domain::<K>::new(n);
    let order_len = order.len();
    let mut checked = checked_usize_to_u64(order_len);
    let mut numeric = checked.ok_or(capacity_error);
    let order_count = numeric?;
    // 顺序复用合同唯一bool槽，先核长度，再记录位图余数。
    let mut has_remainder = order_count != n;
    if has_remainder { return Err(Error::new(ErrorCode::CandidateRejected)); }
    let quotient = n / 8;
    let remainder = n % 8;
    has_remainder = remainder != 0;
    let extra = if has_remainder { 1 } else { 0 };
    checked = checked_add(quotient,extra); numeric = checked.ok_or(capacity_error);
    let marks_count = numeric?;
    let layout64_result = BufferLayout::<u64>::for_capacity(n);
    let layout64 = layout64_result?;
    let layout8_result = BufferLayout::<u8>::for_capacity(marks_count);
    let layout8 = layout8_result?;
    let element_size = size_of::<u64>();
    checked = checked_usize_to_u64(element_size); numeric = checked.ok_or(capacity_error);
    let element_bytes = numeric?;
    checked = checked_mul(n,element_bytes); numeric = checked.ok_or(capacity_error);
    let value_bytes = numeric?;
    checked = checked_mul(order_count,element_bytes); numeric = checked.ok_or(capacity_error);
    let order_bytes = numeric?;
    checked = checked_add(value_bytes,order_bytes); numeric = checked.ok_or(capacity_error);
    let borrowed = numeric?;
    numeric = two_buffer_control_cost::<u64>(); let e64 = numeric?;
    numeric = two_buffer_control_cost::<u8>(); let e8 = numeric?;
    numeric = resource_entry_control_cost::<u64>(); let c03e64 = numeric?;
    numeric = resource_entry_control_cost::<u8>(); let c03e8 = numeric?;
    numeric = u64_property_control_cost::<K>(); let c_property = numeric?;
    checked = const { outer::<K>() }; numeric = checked.ok_or(capacity_error);
    let c_outer = numeric?;
    checked = checked_add(e64,e8); numeric = checked.ok_or(capacity_error);
    let mut control = numeric?;
    checked = checked_add(control,c03e64); numeric = checked.ok_or(capacity_error); control = numeric?;
    checked = checked_add(control,c03e8); numeric = checked.ok_or(capacity_error); control = numeric?;
    checked = checked_add(control,c_property); numeric = checked.ok_or(capacity_error); control = numeric?;
    checked = checked_add(control,c_outer); numeric = checked.ok_or(capacity_error); control = numeric?;
    let payload64 = layout64.allocation_bytes();
    let payload8 = layout8.allocation_bytes();
    checked = checked_mul(payload64,2); numeric = checked.ok_or(capacity_error);
    let mut payload = numeric?;
    checked = checked_add(payload,payload8); numeric = checked.ok_or(capacity_error); payload = numeric?;
    checked = checked_add(borrowed,control); numeric = checked.ok_or(capacity_error);
    let subtotal = numeric?;
    checked = checked_add(subtotal,payload); numeric = checked.ok_or(capacity_error);
    let limit = numeric?;
    checked = checked_sub(limit,reserve_shortfall); numeric = checked.ok_or(capacity_error);
    let reserved = numeric?;
    let ledger_result = ResourceLedger::new(borrowed,control,reserved,limit);
    let ledger = ledger_result?;
    let run_result = run_property_owned(&source,&new_domain,order,layout64,layout8,&ledger,cancel);
    let seal_result = ledger.seal(); seal_result?;
    let snapshot = ledger.snapshot();
    let assembled = (run_result,snapshot);
    Ok(assembled)
}
