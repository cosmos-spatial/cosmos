//! 全阶段受控工作集的固定费用。载荷与共享块另按实际容量预留。

use core::{mem::size_of, slice};

use cosmos_foundation::{
    CancellationState, CancellationToken, Error, Result, cancellation_token_control_cost,
};
use cosmos_diagnostics::{
    Cleanup, Input, Operation, Resource, TerminalFailureFacts, Trigger, terminal_failure_report_control_cost,
};
use cosmos_memory::{
    BufferLayout, Frozen, SharedBuffer, SharedControlLayout,
    buffer_layout_for_capacity_control_cost, shared_control_layout_control_cost, two_buffer_query_control_cost,
};
use cosmos_runtime::{
    BudgetedBuffer, LedgerSnapshot, PreparedResult, ResourceLedger,
    preparation_extension_control_cost, resource_entry_static_control_cost,
    shared_result_control_cost, shared_result_query_planning_control_cost, two_buffer_control_cost,
};

use crate::{
    CheckedPointSetOperation, Point, PointSet, PointSetOperation,
    PointSetOperationAdmission, PointSetOperationCandidate,
    bounds::{BYTE_LIMIT, capacity},
    control::{specified, sum},
    request::RequestFailure,
    set_admission::{InputCosts, ResultPlan},
    set_check::Membership,
};

type Admitted = PointSetOperationAdmission<'static>;
type Candidate = PointSetOperationCandidate<'static, 'static>;
type Checked = CheckedPointSetOperation<'static, 'static>;
type FrozenOwner = BudgetedBuffer<'static, u64, Frozen>;
type Prepared = PreparedResult<'static, u64>;

const QUERY: u64 = specified(two_buffer_query_control_cost());

pub(crate) const PREPARATION: u64 = sum(&[
    // SDK 参数与返回、两次固定预留衔接及核对、两种布局形成路径。
    size_of::<(
        [[&PointSet; 2]; 3],
        [PointSetOperation; 3],
        [Option<&CancellationState>; 3],
        CancellationToken<'_>,
        [Result<PointSet>; 3],
        ResourceLedger,
        Result<ResourceLedger>,
        Admitted,
        Result<Admitted>,
        InputCosts,
        Result<InputCosts>,
        ResultPlan,
        Result<ResultPlan>,
        BufferLayout<u64>,
        Result<BufferLayout<u64>>,
        Result<SharedControlLayout<u64>>,
        [u64; 11],
        [Option<u64>; 5],
        [Result<u64>; 6],
        [Result<()>; 3],
        [bool; 2],
    )>() as u64,
    // 准入拒绝及执行失败留存真实请求、账目和报告的固定槽。
    size_of::<(
        &ResourceLedger, [LedgerSnapshot; 2], Option<RequestFailure>,
        Operation, [Error; 3], Input, Trigger, Resource, Cleanup, [TerminalFailureFacts; 2],
    )>() as u64,
    specified(cancellation_token_control_cost()),
    specified(resource_entry_static_control_cost::<u64>()),
    specified(preparation_extension_control_cost()),
    specified(buffer_layout_for_capacity_control_cost::<u64>()),
    specified(shared_control_layout_control_cost::<u64>()),
    specified(terminal_failure_report_control_cost()),
    specified(shared_result_query_planning_control_cost(Some(QUERY))),
    QUERY,
]);

const _: () = assert!(PREPARATION < BYTE_LIMIT);

const EXECUTION_STATIC: u64 = sum(&[
    PREPARATION,
    // Producer 的两个游标、当前点及按值读取，候选的定容写入与冻结。
    size_of::<(
        [&PointSet; 3], &Admitted, CancellationToken<'_>, [u64; 4], usize, [bool; 4],
        [Option<Point>; 3], [Point; 4], Result<Option<Point>>, Result<Point>,
        Candidate, Result<Candidate>, FrozenOwner, Checked, Result<Checked>,
        Result<BufferLayout<u64>>, Result<()>,
    )>() as u64,
    // Checker 的源探针、候选成员游标、有限基数及顺序状态。
    size_of::<(
        [&[u64]; 6], [Membership<'_>; 3], [slice::Chunks<'_, u64>; 2],
        [slice::Iter<'_, u64>; 2], [u64; 6], [(i32, i32); 4],
        Option<(i32, i32)>, CancellationToken<'_>, [Result<bool>; 2], Result<u64>,
    )>() as u64,
    // 同一冻结所有者的共享准备、回收和最终返回。
    size_of::<(
        &Admitted, &ResourceLedger, CancellationToken<'_>, FrozenOwner, Prepared,
        core::result::Result<Prepared, (Error, FrozenOwner)>,
        core::result::Result<SharedBuffer<u64>, (Error, Prepared)>,
        Result<PointSet>,
    )>() as u64,
]);

/// 固定费用覆盖明确的控制对象和底层调用，不含机器栈帧或平台共享设施。
pub(crate) fn execution() -> Result<u64> {
    let shared = shared_result_control_cost::<u64>()?;
    let buffer = two_buffer_control_cost::<u64>()?;
    EXECUTION_STATIC.checked_add(shared)
        .and_then(|sum| sum.checked_add(buffer))
        .ok_or_else(capacity)
}
