use core::mem::size_of;
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_foundation::checked::{checked_add, checked_mul, checked_sub, checked_usize_to_u64};
use cosmos_graph_schema::DirectedGraphSource;
use cosmos_graph_checker::{check_directed_topology_csr, directed_topology_checker_control_cost};
use cosmos_memory::BufferLayout;
use cosmos_runtime::{BudgetedBuffer, ResourceLedger, resource_entry_control_cost};
use super::{common::{observe, read64}, copy::copy_fixture, cost::{Outcome, HOST_K, HOST_PARENT}};

/// 一块真实 u64 owner 经 copy→freeze→独立 Checker，随后读取实际已检头。
///
/// fixture 按自身真实长度申请/冻结，坏 shape 不被布局预筛。Source、写借用、
/// 完整冻结/检查 Result、错误 tuple 及原 owner 均保留实际责任；无断言、
/// 格式化、闭包或变异器。O(m+W+n)/O(1) 控制，一个 W 字块，不签发发布。
fn run_checker_owned(n: u64, sources: &[u64], targets: &[u64], fixture: &[u64], allocation: BufferLayout<u64>, ledger: &ResourceLedger, token: CancellationToken<'_>) -> Result<()> {
    let source_result = DirectedGraphSource::new(n, sources, targets, token);
    let source = source_result?;
    let allocation_result = BudgetedBuffer::try_allocate(ledger, allocation);
    let mut owner = allocation_result?;
    {
        let owner_ref = &mut owner;
        let mut loan = owner_ref.loan();
        let loan_ref = &mut loan;
        let copied = copy_fixture(fixture, loan_ref, token);
        copied?;
    }
    let expected = fixture.len();
    let freeze_result = owner.freeze(expected);
    let frozen = match freeze_result {
        Ok(matched_frozen) => matched_frozen,
        Err(freeze_failure) => {
            let (freeze_error, recovered) = freeze_failure;
            drop(recovered);
            return Err(freeze_error);
        }
    };
    let source_ref = &source;
    let checked_result = check_directed_topology_csr(source_ref, frozen, token);
    let checked = match checked_result {
        Ok(matched_checked) => matched_checked,
        Err(check_failure) => {
            let (check_error, returned_frozen) = check_failure;
            drop(returned_frozen);
            return Err(check_error);
        }
    };
    {
        let checked_ref = &checked;
        let read_result = checked_ref.packed_for(source_ref);
        let packed = read_result?;
        let numeric = read64(packed, 0);
        let header = numeric?;
        let invalid = header != n;
        if invalid { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    }
    drop(checked);
    Ok(())
}

/// 计量三份不重叠实际借用及单块真实存储，业务失败后仍回收并 seal。
///
/// E=Hhost+max(C06C,C03E64,Khost)，L=B+E+D，R=L-shortfall，全部受检。
/// 规划或 new 失败尚无账目，不伪造 seal；入口取消先于规划。成功、拒绝和
/// 取得后的失败均在 owner 结束后封账，返回业务结果及真实快照。O(n+m+W)，
/// 控制 O(1)，单 W 字动态块；测试驱动准备和断言在此宿主之外。
pub fn checker_round_trip(n: u64, sources: &[u64], targets: &[u64], fixture: &[u64], shortfall: u64, token: CancellationToken<'_>) -> Result<Outcome> {
    let observed = observe(token);
    observed?;
    let size_error = Error::new(ErrorCode::RepresentationCapacityExceeded);
    let source_len = sources.len();
    let target_len = targets.len();
    let fixture_len = fixture.len();
    let element_size = size_of::<u64>();
    let mut checked = checked_usize_to_u64(source_len);
    let mut numeric = checked.ok_or(size_error);
    let source_count = numeric?;
    checked = checked_usize_to_u64(target_len); numeric = checked.ok_or(size_error);
    let target_count = numeric?;
    checked = checked_usize_to_u64(fixture_len); numeric = checked.ok_or(size_error);
    let fixture_count = numeric?;
    checked = checked_usize_to_u64(element_size); numeric = checked.ok_or(size_error);
    let element_bytes = numeric?;
    checked = checked_add(source_count, target_count); numeric = checked.ok_or(size_error);
    let mut borrowed_elements = numeric?;
    checked = checked_add(borrowed_elements, fixture_count); numeric = checked.ok_or(size_error);
    borrowed_elements = numeric?;
    checked = checked_mul(borrowed_elements, element_bytes); numeric = checked.ok_or(size_error);
    let borrowed = numeric?;
    let requested = BufferLayout::<u64>::for_capacity(fixture_count);
    let allocation = requested?;
    numeric = directed_topology_checker_control_cost();
    let c06c = numeric?;
    numeric = resource_entry_control_cost::<u64>();
    let entry = numeric?;
    checked = HOST_K; numeric = checked.ok_or(size_error);
    let helper_cost = numeric?;
    checked = HOST_PARENT; numeric = checked.ok_or(size_error);
    let parent = numeric?;
    let mut child = c06c;
    let mut larger = entry > child;
    if larger { child = entry; }
    larger = helper_cost > child;
    if larger { child = helper_cost; }
    checked = checked_add(parent, child); numeric = checked.ok_or(size_error);
    let control = numeric?;
    let allocation_ref = &allocation;
    let payload = allocation_ref.allocation_bytes();
    checked = checked_add(borrowed, control); numeric = checked.ok_or(size_error);
    let subtotal = numeric?;
    checked = checked_add(subtotal, payload); numeric = checked.ok_or(size_error);
    let limit = numeric?;
    checked = checked_sub(limit, shortfall); numeric = checked.ok_or(size_error);
    let reserved = numeric?;
    let created = ResourceLedger::new(borrowed, control, reserved, limit);
    let ledger = created?;
    let ledger_ref = &ledger;
    let run_result = run_checker_owned(n, sources, targets, fixture, allocation, ledger_ref, token);
    let seal_result = ledger_ref.seal();
    seal_result?;
    let snapshot = ledger_ref.snapshot();
    let assembled = (run_result, snapshot);
    Ok(assembled)
}
