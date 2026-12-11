//! 完整真实单 owner 消费者；仅 cfg(test)，不增加生产数值编排 API。

use core::{cmp::Ordering,mem::size_of};
use cosmos_foundation::{CancellationState,CancellationToken,Error,ErrorCode,Result};
use cosmos_foundation::checked::{checked_usize_to_u64,checked_add,checked_mul,checked_sub};
use cosmos_memory::{BufferLayout,Building};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger,LedgerSnapshot,two_buffer_control_cost,resource_entry_control_cost};
use crate::{NaturalCapacity,natural_from_canonical_limbs,compare_natural,common::observe};
use super::{copy::copy_left,finish::finish,cost};

pub(super) type Out = (Result<Ordering>,LedgerSnapshot);

/// 两独立实际输入和独立 state 的完整资源消费者，B 精确覆盖两片及 state 一次。
/// 入口先取消；所有规划/尺寸/new 失败为外 Err，不伪造快照。
/// E=C_static+max(M03B32,K32)，D 为唯一真实左块，L=B+E+D、R=L−shortfall。
/// shortfall 仅为验证参数。取得 owner 后业务失败仍先真实释放再封账。
/// 只返回 Ordering/错误及快照，输入/state全程有效且互不重叠，无借用或 owner 逃逸。
/// O(n+m) 最坏时间/O(n) 真实拥有容量加 O(1) 控制，n/m 为两输入字数；
/// 无新生产后端、无巨大 OOM 实验，正常清理由既有配对 System TCB 完成。
pub(super) fn natural_round_trip(left: &[u32], right: &[u32], state: &CancellationState, reserve_shortfall: u64) -> Result<Out> {
    let token = state.token();
    let observed = observe(token);
    match observed { Ok(()) => (), Err(error) => return Err(error) }
    let nl = left.len();
    let nr = right.len();
    let element_size = size_of::<u32>();
    let state_size = size_of::<CancellationState>();
    let mut checked = checked_usize_to_u64(nl);
    let left_count = match checked { Some(left_count) => left_count, None => return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)) };
    checked = checked_usize_to_u64(nr);
    let right_count = match checked { Some(right_count) => right_count, None => return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)) };
    checked = checked_usize_to_u64(element_size);
    let element_bytes = match checked { Some(element_bytes) => element_bytes, None => return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)) };
    checked = checked_usize_to_u64(state_size);
    let state_bytes = match checked { Some(state_bytes) => state_bytes, None => return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)) };
    checked = checked_mul(left_count,element_bytes);
    let left_bytes = match checked { Some(left_bytes) => left_bytes, None => return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)) };
    checked = checked_mul(right_count,element_bytes);
    let right_bytes = match checked { Some(right_bytes) => right_bytes, None => return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)) };
    checked = checked_add(left_bytes,right_bytes);
    let array_bytes = match checked { Some(array_bytes) => array_bytes, None => return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)) };
    checked = checked_add(array_bytes,state_bytes);
    let borrowed = match checked { Some(borrowed) => borrowed, None => return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)) };
    let empty = nl == 0;
    let max_bits;
    if empty { max_bits = 1; } else {
        checked = checked_mul(left_count,32);
        max_bits = match checked { Some(max_bits) => max_bits, None => return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)) };
    }
    let planned = NaturalCapacity::for_max_bits(max_bits);
    let capacity = match planned { Ok(capacity) => capacity, Err(error) => return Err(error) };
    let limb_capacity = capacity.limb_capacity();
    let too_small = limb_capacity < nl;
    if too_small { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    let layout = capacity.allocation_layout();
    let payload = layout.allocation_bytes();
    checked = const { cost::static_control() };
    let static_control = match checked { Some(static_control) => static_control, None => return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)) };
    let mut query_result = two_buffer_control_cost::<u32>();
    let e03b = match query_result { Ok(e03b) => e03b, Err(error) => return Err(error) };
    query_result = resource_entry_control_cost::<u32>();
    let entry = match query_result { Ok(entry) => entry, Err(error) => return Err(error) };
    let runtime_larger = entry > e03b;
    let runtime_bound = if runtime_larger { entry } else { e03b };
    checked = checked_add(static_control,runtime_bound);
    let control = match checked { Some(control) => control, None => return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)) };
    checked = checked_add(borrowed,control);
    let fixed = match checked { Some(fixed) => fixed, None => return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)) };
    checked = checked_add(fixed,payload);
    let limit = match checked { Some(limit) => limit, None => return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)) };
    checked = checked_sub(limit,reserve_shortfall);
    let reserved = match checked { Some(reserved) => reserved, None => return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)) };
    let created = ResourceLedger::new(borrowed,control,reserved,limit);
    let ledger = match created { Ok(ledger) => ledger, Err(error) => return Err(error) };
    let ledger_ref = &ledger;
    let run_result = run_owned(ledger_ref,left,right,layout,token);
    let output = finish(ledger_ref,run_result,token);
    Ok(output)
}

/// 实际单块复制后比较；每个退出点都先结束视图/Loan，再析构 owner。
/// owner 的字段顺序先归还 System 再消费 Live；申请失败由原 PendingGuard 撤回。
/// 没有 forget、第二 owner/Pending 或提前 seal，故正常返回 Open/U=E/P0。
/// copy 成功且实际 Loan.len 等于完整左长后才形成视图；取消前缀不可冒充数值。
/// O(n+m) 最坏时间，真实完整左容量持续计费；额外控制 O(1)，不扩大容量。
/// 所有借用均在调用内结束，返回仅标量/错误，不轮询清理或请求新存储。
pub(super) fn run_owned(ledger: &ResourceLedger, left: &[u32], right: &[u32], layout: BufferLayout<u32>, token: CancellationToken<'_>) -> Result<Ordering> {
    let allocation = BudgetedBuffer::<u32,Building>::try_allocate(ledger,layout);
    let mut owner = match allocation { Ok(owner) => owner, Err(error) => return Err(error) };
    let owner_ref = &mut owner;
    let mut loan = owner_ref.loan();
    let copy_loan = &mut loan;
    let copied = copy_left(left,copy_loan,token);
    match copied { Ok(()) => (), Err(error) => return Err(error) }
    let read_loan = &loan;
    let copied_len = read_loan.len();
    let expected_len = left.len();
    let inconsistent = copied_len != expected_len;
    if inconsistent { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    let copied_limbs = read_loan.as_slice();
    let left_constructed = natural_from_canonical_limbs(copied_limbs,token);
    let left_natural = match left_constructed { Ok(left_natural) => left_natural, Err(error) => return Err(error) };
    let right_constructed = natural_from_canonical_limbs(right,token);
    let right_natural = match right_constructed { Ok(right_natural) => right_natural, Err(error) => return Err(error) };
    let left_ref = &left_natural;
    let right_ref = &right_natural;
    let comparison = compare_natural(left_ref,right_ref,token);
    comparison
}
