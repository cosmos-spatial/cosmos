//! 从已核定 Layout/费用开始的具名单 owner 闭环；断言与输出均在入口外。

use core::mem::size_of;

use cosmos_foundation::{Error, ErrorCode, Result};
use cosmos_foundation::checked::{checked_add, checked_mul};
use cosmos_memory::{BufferLayout, LoanBuffer};
use cosmos_runtime::{BudgetedBuffer, LedgerSnapshot, LedgerState, ResourceLedger, resource_entry_control_cost, two_buffer_control_cost};

type Out = (Result<()>, Option<LedgerSnapshot>);

const _: () = assert!(size_of::<&ResourceLedger>() <= size_of::<ResourceLedger>());

/// 在真实取得 owner 和 Loan 后返回成功或具名受控错误。
///
/// 前件为已建立 Open 账目、已受检 Layout 和完整费用覆盖；不在此规划或断言。
/// 全部返回路径先结束 Loan 再按既有字段顺序归还实际块并消费费用；不读取或
/// 写入载荷，不格式化、回调或使用生产故障开关。控制 O(1)，平台延迟另核。
fn run_one(ledger: &ResourceLedger, layout: BufferLayout<u64>, reject_after_loan: bool) -> Result<()> {
    let allocation = BudgetedBuffer::try_allocate(ledger, layout);
    let mut owner = allocation?;
    let _loan = owner.loan();
    if reject_after_loan {
        return Err(Error::new(ErrorCode::CandidateRejected));
    }
    Ok(())
}

/// 从已核定参数创建账目，在 owner 完整退出后无条件 seal，再取得实际快照。
///
/// new 失败返回原错误且无快照；已有账目时，seal 成功保留原运行结果，失败
/// 返回 IIV 并带实际快照。不会用 ? 跳过封账。费用、借用输入和动态申请量
/// 由调用前计划覆盖；无对外借用，控制 O(1)，无断言、格式化或上游规划。
fn resource_round_trip(
    layout: BufferLayout<u64>, borrowed: u64, control: u64,
    reserved: u64, limit: u64, reject_after_loan: bool,
) -> Out {
    let ledger_result = ResourceLedger::new(borrowed, control, reserved, limit);
    let ledger = match ledger_result {
        Ok(ledger) => ledger,
        Err(error) => return (Err(error), None),
    };
    let run_result = run_one(&ledger, layout, reject_after_loan);
    let seal_result = ledger.seal();
    let snapshot = ledger.snapshot();
    let final_result = match seal_result {
        Ok(()) => run_result,
        Err(_error) => Err(Error::new(ErrorCode::InternalInvariantViolation)),
    };
    (final_result, Some(snapshot))
}

/// 所有规划都在受控入口外执行；已批准 E03B 保持单一来源，不重造其私有布局。
fn host_control() -> u64 {
    fn s<T>() -> u64 { u64::try_from(size_of::<T>()).unwrap() }
    fn add(a: u64, b: u64) -> u64 { checked_add(a, b).unwrap() }
    fn mul(a: u64, b: u64) -> u64 { checked_mul(a, b).unwrap() }
    let outer = add(add(add(add(add(add(add(
        s::<BufferLayout<u64>>(), mul(s::<u64>(), 4)), s::<bool>()),
        mul(s::<Result<()>>(), 3)), s::<LedgerSnapshot>()), s::<Option<LedgerSnapshot>>()),
        mul(s::<Out>(), 2)), mul(s::<Error>(), 2));
    let helper = add(add(add(add(s::<BufferLayout<u64>>(), s::<bool>()),
        s::<LoanBuffer<'_, u64>>()), s::<Result<()>>()), s::<Error>());
    let error_new = add(s::<ErrorCode>(), s::<Error>());
    let host = add(add(outer, helper), error_new);
    let e03b = two_buffer_control_cost::<u64>().unwrap();
    let c03e = resource_entry_control_cost::<u64>().unwrap();
    let control = add(add(add(mul(e03b, 2), c03e), s::<Result<ResourceLedger>>()), host);

    // 另一组 u128 表达核宿主组合；新共享链本身由 crate 内真实私有类型参考核验。
    let outer_reference = size_of::<BufferLayout<u64>>() as u128 + 4 * size_of::<u64>() as u128
        + size_of::<bool>() as u128 + 3 * size_of::<Result<()>>() as u128
        + size_of::<LedgerSnapshot>() as u128 + size_of::<Option<LedgerSnapshot>>() as u128
        + 2 * size_of::<Out>() as u128 + 2 * size_of::<Error>() as u128;
    let helper_reference = size_of::<BufferLayout<u64>>() as u128 + size_of::<bool>() as u128
        + size_of::<LoanBuffer<'_, u64>>() as u128 + size_of::<Result<()>>() as u128 + size_of::<Error>() as u128;
    let host_reference = outer_reference + helper_reference + size_of::<ErrorCode>() as u128 + size_of::<Error>() as u128;
    assert_eq!(u128::from(host), host_reference);
    assert_eq!(u128::from(control), 2 * u128::from(e03b) + u128::from(c03e)
        + size_of::<Result<ResourceLedger>>() as u128 + host_reference);
    println!("单owner宿主: E03B={e03b} C03E={c03e} H_outer={outer} H_helper={helper} C_Error_new={error_new} C_host={host} R<D>={} E_host={control}", s::<Result<ResourceLedger>>());
    control
}

fn assert_error(result: Result<()>, code: ErrorCode) {
    assert_eq!(result.unwrap_err(), Error::new(code));
}

fn assert_sealed(snapshot: Option<LedgerSnapshot>, borrowed: u64, control: u64, high_water: u64) {
    let snapshot = snapshot.expect("已建立账目必须返回实际快照");
    assert_eq!(snapshot.state, LedgerState::Sealed);
    assert_eq!(snapshot.borrowed, borrowed);
    assert_eq!(snapshot.exit, control);
    assert_eq!(snapshot.used, control);
    assert_eq!(snapshot.pending, 0);
    assert_eq!(snapshot.high_water, high_water);
}

#[test]
fn success_and_rejection_after_real_loan_release_before_seal() {
    let layout = BufferLayout::<u64>::for_capacity(4).unwrap();
    let borrowed = 8;
    let control = host_control();
    let limit = checked_add(checked_add(borrowed, control).unwrap(), layout.allocation_bytes()).unwrap();
    let (result, snapshot) = resource_round_trip(layout, borrowed, control, limit, limit, false);
    result.unwrap();
    assert_sealed(snapshot, borrowed, control, limit);
    let (result, snapshot) = resource_round_trip(layout, borrowed, control, limit, limit, true);
    assert_error(result, ErrorCode::CandidateRejected);
    assert_sealed(snapshot, borrowed, control, limit);
    println!("非零实际闭环: B={borrowed} E={control} payload={} H={limit}；成功与取得Loan后拒绝均Sealed/U=E/P=0", layout.allocation_bytes());
}

#[test]
fn budget_rejection_new_failures_and_zero_capacity_keep_coverage() {
    let layout = BufferLayout::<u64>::for_capacity(4).unwrap();
    let borrowed = 8;
    let control = host_control();
    let fixed = checked_add(borrowed, control).unwrap();
    let limit = checked_add(fixed, layout.allocation_bytes()).unwrap();
    let (result, snapshot) = resource_round_trip(layout, borrowed, control, fixed, limit, false);
    assert_error(result, ErrorCode::BudgetExceeded);
    assert_sealed(snapshot, borrowed, control, fixed);

    let (result, snapshot) = resource_round_trip(layout, borrowed, control, fixed - 1, limit, false);
    assert_error(result, ErrorCode::BudgetExceeded);
    assert_eq!(snapshot, None);
    let (result, snapshot) = resource_round_trip(layout, borrowed, control, limit, fixed, false);
    assert_error(result, ErrorCode::BudgetExceeded);
    assert_eq!(snapshot, None);
    let (result, snapshot) = resource_round_trip(layout, u64::MAX, control, u64::MAX, u64::MAX, false);
    assert_error(result, ErrorCode::RepresentationCapacityExceeded);
    assert_eq!(snapshot, None);

    let zero = BufferLayout::<u64>::for_capacity(0).unwrap();
    let (result, snapshot) = resource_round_trip(zero, borrowed, control, fixed, fixed, false);
    result.unwrap();
    assert!(control > 0);
    assert_eq!(zero.allocation_bytes(), 0);
    assert_sealed(snapshot, borrowed, control, fixed);
    println!("预算拒绝仍封账；new的不足/超limit/加法溢出均无快照；零容量E={control} H={fixed}，取得Loan后Sealed/U=E/P=0");
}
