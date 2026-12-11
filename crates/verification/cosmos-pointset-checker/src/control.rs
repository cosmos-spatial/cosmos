//! 按入口的实际持有关系钉住准备和执行的固定控制费用。

use core::mem::size_of;

use cosmos_foundation::{
    CancellationState, CancellationToken, Error, Result, cancellation_token_control_cost,
};
use cosmos_diagnostics::{
    Cleanup, Input, Operation, Resource, TerminalFailureFacts, Trigger, terminal_failure_report_control_cost,
};
use cosmos_index::{
    SortedIndices, U8BitmapCheckSupportCosts, U64KeySource, u8_bitmap_check_support_costs,
    u64_index_static_control_cost,
};
use cosmos_memory::{
    BufferLayout, Building, Frozen, LoanBuffer, SharedBuffer, SharedControlLayout,
    buffer_layout_for_capacity_control_cost, shared_control_layout_control_cost,
    two_buffer_query_control_cost,
};
use cosmos_runtime::{
    BudgetedBuffer, LedgerSnapshot, PreparedResult, ResourceLedger,
    preparation_extension_control_cost, resource_entry_static_control_cost,
    shared_result_control_cost, shared_result_query_planning_control_cost, two_buffer_control_cost,
};

use crate::{
    CheckedPointSet, PointBatch, PointSet, PointSetAdmission, PointSetCandidate,
    bounds::{BYTE_LIMIT, InputLayout, Plan, capacity},
    request::RequestFailure,
};

pub(crate) const fn specified(value: Option<u64>) -> u64 {
    match value {
        Some(value) => value,
        None => panic!("PointSet 固定费用不可表示"),
    }
}

pub(crate) const fn sum(costs: &[u64]) -> u64 {
    let mut total = 0u64;
    let mut index = 0;
    while index < costs.len() {
        total = specified(total.checked_add(costs[index]));
        index += 1;
    }
    total
}

type SortOwner = BudgetedBuffer<'static, u64, Building>;
type Candidate = PointSetCandidate<'static, 'static>;
type Checked = CheckedPointSet<'static, 'static>;
type Admitted = PointSetAdmission<'static>;

/// prepare 的固定上界在入口借用形成时即确定。表中分组为实际源码路径的
/// 参数、长期局部及由同次调用保留的返回值；保守地同时计准备、规划、退出。
/// 已有底层查询以 const 取得报价，执行期只读取静态值。
const PREP_HELD: u64 = sum(&[
    // SDK 转交原 batch 和状态；准入保存 token 与即将移交的固定 owner。
    size_of::<(PointBatch<'_>, Option<&CancellationState>, Result<PointSet>)>() as u64,
    size_of::<(
        PointBatch<'_>,
        Option<&CancellationState>,
        CancellationToken<'_>,
        ResourceLedger,
        Result<ResourceLedger>,
        Admitted,
        Result<Admitted>,
    )>() as u64,
    // 规模计算、布局和预算预检，含保留的七个预算量和两种布局的完整结果。
    size_of::<(
        InputLayout,
        Result<InputLayout>,
        Plan,
        Result<Plan>,
        BufferLayout<u8>,
        Result<BufferLayout<u8>>,
        Result<SharedControlLayout<u64>>,
        [u64; 7],
        [Option<u64>; 4],
        [Result<u64>; 5],
    )>() as u64,
    // 坐标扫描、取消或原始错误，并保留实际账目快照至诊断。
    size_of::<(
        usize,
        (i64, i64),
        Option<(i64, i64)>,
        Option<u64>,
        Error,
        Result<()>,
        [LedgerSnapshot; 2],
        Option<RequestFailure>,
    )>() as u64,
    // 账前/账后失败均走同一形成链；实际 facts、其组装右值及外层选中错误。
    size_of::<(
        Option<Plan>,
        Option<u64>,
        Option<u64>,
        Operation,
        Error,
        Error,
        Input,
        Trigger,
        Resource,
        Cleanup,
        TerminalFailureFacts,
        TerminalFailureFacts,
    )>() as u64,
]);

const BITMAP: U8BitmapCheckSupportCosts = match u8_bitmap_check_support_costs() {
    Some(costs) => costs,
    None => panic!("PointSet 位图固定费用不可表示"),
};

// 两种封闭整数缓冲的 Q03B 查询使用同一 Memory 公式。
const TWO_BUFFER_QUERY: u64 = specified(two_buffer_query_control_cost());

pub(crate) const PREPARATION: u64 = sum(&[
    PREP_HELD,
    specified(terminal_failure_report_control_cost()),
    specified(cancellation_token_control_cost()),
    specified(resource_entry_static_control_cost::<u64>()),
    specified(preparation_extension_control_cost()),
    specified(buffer_layout_for_capacity_control_cost::<u64>()),
    specified(shared_control_layout_control_cost::<u64>()),
    BITMAP.bytes,
    BITMAP.layout,
    // 业务费用查询仍在准备期执行；单独覆盖其实际查询链。
    specified(shared_result_query_planning_control_cost(Some(
        TWO_BUFFER_QUERY,
    ))),
    TWO_BUFFER_QUERY,
]);

const _: () = assert!(PREPARATION < BYTE_LIMIT);

/// 正式执行仍存活准备控制与正式路径。创建、独立检查、共享收口分段执行；
/// 下列保守加和涵盖各阶段可共存的 owner/借用及其成功、失败返回槽。
const RUN_HELD: u64 = sum(&[
    // 排序阶段：三个 owner、键/排序视图、两个排列 loan 及候选重叠。
    size_of::<(
        SortOwner,
        SortOwner,
        SortOwner,
        Result<SortOwner>,
        U64KeySource<'_, ()>,
        SortedIndices<'_, '_, '_, ()>,
        LoanBuffer<'_, u64>,
        LoanBuffer<'_, u64>,
        Candidate,
        Result<Candidate>,
        [u64; 5],
        Option<u64>,
        Result<()>,
    )>() as u64,
    // 检查阶段：实际冻结结果、位图 owner、候选与原始位置和比较对象。
    size_of::<(
        BudgetedBuffer<'_, u64, Frozen>,
        BudgetedBuffer<'_, u8, Building>,
        Result<BudgetedBuffer<'_, u8, Building>>,
        Checked,
        Result<Checked>,
        &[u64],
        [(i64, i64); 3],
        [usize; 5],
        Option<(i64, i64)>,
        Result<()>,
    )>() as u64,
    // 提交阶段：原载荷、共享准备槽、同一载荷的返回句柄及外层 Result。
    size_of::<(
        BudgetedBuffer<'_, u64, Frozen>,
        PreparedResult<'_, u64>,
        core::result::Result<PreparedResult<'_, u64>, (Error, BudgetedBuffer<'_, u64, Frozen>)>,
        core::result::Result<SharedBuffer<u64>, (Error, PreparedResult<'_, u64>)>,
        PointSet,
        CancellationToken<'_>,
        &ResourceLedger,
        &PointSetAdmission<'_>,
        Result<PointSet>,
        Result<PointSet>,
        Result<PointSet>,
    )>() as u64,
]);

const EXECUTION_STATIC: u64 = sum(&[
    PREPARATION,
    RUN_HELD,
    specified(u64_index_static_control_cost::<()>()),
    BITMAP.prepare,
    BITMAP.reset,
    BITMAP.mark,
    // 扫描与清零同为固定字节段；另计扫描尾部掩码和位置槽。
    BITMAP.reset,
    size_of::<(u64, usize, u8, bool, Result<bool>)>() as u64,
]);

pub(crate) fn execution() -> Result<u64> {
    let shared = shared_result_control_cost::<u64>()?;
    let wide = two_buffer_control_cost::<u64>()?;
    let narrow = two_buffer_control_cost::<u8>()?;
    EXECUTION_STATIC
        .checked_add(shared)
        .and_then(|sum| sum.checked_add(wide))
        .and_then(|sum| sum.checked_add(narrow))
        .ok_or_else(capacity)
}
