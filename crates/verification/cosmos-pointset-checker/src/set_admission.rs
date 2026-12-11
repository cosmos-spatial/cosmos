use core::{cell::Cell, mem::size_of, ptr};

use cosmos_foundation::{CancellationState, CancellationToken, Error, ErrorCode, ErrorStage, Result};
use cosmos_diagnostics::{NumberFact, Operation, TerminalFailureFacts, Trigger};
use cosmos_memory::{BufferLayout, SharedControlLayout};
use cosmos_runtime::{LedgerState, ResourceLedger};

use crate::{
    PointSet,
    PointSetOperation::{self, Difference, Intersection, SymmetricDifference, Union},
    bounds::{BYTE_LIMIT, POINT_LIMIT, at, capacity, count64, observe},
    diagnostics::{self, budget_trigger},
    request::RequestFailure,
    set_control,
};

/// 绑定两份已发布的不可变输入、运算方向、取消状态和本次资源预留。
pub struct PointSetOperationAdmission<'a> {
    inputs: [&'a PointSet; 2],
    operation: PointSetOperation,
    pub(crate) ledger: ResourceLedger,
    pub(crate) cancel: CancellationToken<'a>,
    input_costs: InputCosts,
    plan: ResultPlan,
    failed_request: Cell<Option<RequestFailure>>,
    oversized: Cell<Option<u64>>,
}

#[derive(Clone, Copy)]
pub(crate) struct InputCosts {
    occurrences: u64,
    borrowed: u64,
    bound: u64,
}

#[derive(Clone, Copy)]
pub(crate) struct ResultPlan {
    dynamic_peak: u64,
    pub(crate) shared_bytes: u64,
}

impl InputCosts {
    fn new(
        left: &PointSet,
        right: &PointSet,
        operation: PointSetOperation,
        state: Option<&CancellationState>,
    ) -> Result<Self> {
        let occurrences = left.len().checked_add(right.len()).ok_or_else(capacity)?;
        let alias = left.shares_storage_with(right);
        let bound = match operation {
            Difference | SymmetricDifference if alias => 0,
            Union if alias => left.len(),
            Union | SymmetricDifference => occurrences,
            Intersection => left.len().min(right.len()),
            Difference => left.len(),
        }
        .min(POINT_LIMIT);

        // 包装及动态载荷各按真实别名计量。单独构造的等值输入仍借用两份载荷。
        let wrappers = if ptr::eq(left, right) { 1 } else { 2 };
        let wrapper_bytes = count64(wrappers * size_of::<PointSet>())?;
        let state_bytes = count64(state.map_or(0, core::mem::size_of_val))?;
        let right_storage = if alias { 0 } else { right.storage_bytes() };
        let borrowed = left
            .storage_bytes()
            .checked_add(right_storage)
            .and_then(|bytes| bytes.checked_add(wrapper_bytes))
            .and_then(|bytes| bytes.checked_add(state_bytes))
            .ok_or_else(capacity)?;
        Ok(Self { occurrences, borrowed, bound })
    }
}

impl ResultPlan {
    fn new(bound: u64) -> Result<Self> {
        let payload = BufferLayout::<u64>::for_capacity(bound)?.allocation_bytes();
        let shared_bytes = if bound == 0 {
            0
        } else {
            SharedControlLayout::<u64>::for_type()?.allocation_bytes()
        };
        let dynamic_peak = payload.checked_add(shared_bytes).ok_or_else(capacity)?;
        Ok(Self { dynamic_peak, shared_bytes })
    }
}

impl<'a> PointSetOperationAdmission<'a> {
    /// 入口先观察取消，再计量实际借用。依据已认证的输入点数和操作
    /// 取得完整阶段预留。结果点数上界用于规划，实际容量拒绝在构造
    /// 得到有效结果点数后判定。时间和辅助空间均为 O(1)，无动态申请。
    pub fn admit(
        left: &'a PointSet,
        right: &'a PointSet,
        operation: PointSetOperation,
        state: Option<&'a CancellationState>,
    ) -> Result<Self> {
        Self::admit_with_outer_control(left, right, operation, state, 0)
    }

    /// 计入随两个输入与结果候选同时存活的调用方受控费用。
    pub fn admit_with_outer_control(
        left: &'a PointSet,
        right: &'a PointSet,
        operation: PointSetOperation,
        state: Option<&'a CancellationState>,
        outer: u64,
    ) -> Result<Self> {
        let cancel = state.map_or(CancellationToken::empty(), CancellationState::token);
        observe(cancel, ErrorStage::InputValidation)?;
        let stage = ErrorStage::ResourceAdmission;
        let preparation = set_control::PREPARATION.checked_add(outer)
            .ok_or_else(|| at(stage)(capacity()))?;
        let ledger = ResourceLedger::new(0, preparation, preparation, BYTE_LIMIT)
            .map_err(at(stage))?;
        let fail_preparation = |rows, peak, error, trigger| {
            let (facts, selected) = diagnostics::ledger_failure(
                &ledger, Operation::PointSetBoolean, rows, peak, error, trigger, None,
            );
            diagnostics::report(facts);
            selected
        };
        let input_costs = InputCosts::new(left, right, operation, state)
            .map_err(|error| fail_preparation(None, None, at(stage)(error), Trigger::Unavailable))?;
        let early = |error, trigger| {
            fail_preparation(Some(input_costs.occurrences), None, error, trigger)
        };
        observe(cancel, stage).map_err(|error| early(error, Trigger::Unavailable))?;
        let admitted_input = input_costs.borrowed.checked_add(preparation)
            .ok_or_else(|| early(at(stage)(capacity()), Trigger::Unavailable))?;
        ledger.extend_preparation(input_costs.borrowed, preparation, admitted_input)
            .map_err(|error| early(at(stage)(error), budget_trigger(error, admitted_input)))?;

        let plan = ResultPlan::new(input_costs.bound)
            .map_err(|error| early(at(stage)(error), Trigger::Unavailable))?;
        let fixed = set_control::execution()
            .and_then(|cost| cost.checked_add(outer).ok_or_else(capacity))
            .map_err(|error| early(at(stage)(error), Trigger::Unavailable))?;
        let reserved = input_costs.borrowed.checked_add(fixed)
            .and_then(|amount| amount.checked_add(plan.dynamic_peak))
            .ok_or_else(|| early(at(stage)(capacity()), Trigger::Unavailable))?;
        let fail_plan = |error, trigger| {
            fail_preparation(Some(input_costs.occurrences), Some(plan.dynamic_peak), error, trigger)
        };
        observe(cancel, stage).map_err(|error| fail_plan(error, Trigger::Unavailable))?;
        ledger.extend_preparation(input_costs.borrowed, fixed, reserved)
            .map_err(|error| fail_plan(at(stage)(error), budget_trigger(error, reserved)))?;

        let actual = ledger.snapshot();
        if actual.state != LedgerState::Open
            || actual.borrowed != input_costs.borrowed
            || actual.exit != fixed
            || actual.used != fixed
            || actual.pending != 0
            || actual.reserved != reserved
            || actual.limit != BYTE_LIMIT
        {
            let error = at(stage)(Error::new(ErrorCode::InternalInvariantViolation));
            return Err(fail_plan(error, Trigger::Unavailable));
        }
        Ok(Self {
            inputs: [left, right],
            operation,
            ledger,
            cancel,
            input_costs,
            plan,
            failed_request: Cell::new(None),
            oversized: Cell::new(None),
        })
    }

    pub fn operands(&self) -> [&'a PointSet; 2] {
        self.inputs
    }

    pub fn operation(&self) -> PointSetOperation {
        self.operation
    }

    pub fn cancellation(&self) -> CancellationToken<'a> {
        self.cancel
    }

    /// 本次预留能支持的候选点数上界。仅当输入关系证明必空时为零。
    pub fn result_capacity_bound(&self) -> u64 {
        self.input_costs.bound
    }

    pub(crate) fn shared_bytes(&self) -> u64 {
        self.plan.shared_bytes
    }

    pub(crate) fn check_count(&self, count: u64) -> Result<()> {
        let stage = ErrorStage::CandidateConstruction;
        if count > POINT_LIMIT {
            self.oversized.set(Some(count));
            return Err(at(stage)(capacity()));
        }
        if count > self.input_costs.bound {
            return Err(at(stage)(Error::new(ErrorCode::InternalInvariantViolation)));
        }
        Ok(())
    }

    pub(crate) fn capture_request_error(&self, error: Error, bytes: u64) -> Error {
        self.failed_request.set(RequestFailure::capture(error, bytes, self.ledger.snapshot()));
        error
    }

    /// 候选所有者释放后封账，报告本次最初失败及实际申请点。
    pub fn fail(&self, error: Error) -> Error {
        let (facts, selected) = self.finish_failure(error);
        diagnostics::report(facts);
        selected
    }

    pub(crate) fn finish_failure(&self, error: Error) -> (TerminalFailureFacts, Error) {
        let request = self.failed_request.take().filter(|request| request.matches(error));
        let oversized = self.oversized.take().filter(|_| {
            error == at(ErrorStage::CandidateConstruction)(capacity())
        });
        let trigger = if let Some(request) = request {
            request.trigger()
        } else if let Some(actual) = oversized {
            Trigger::ElementCount {
                actual: NumberFact::Known(actual),
                allowed: NumberFact::Known(POINT_LIMIT),
            }
        } else if error.code == ErrorCode::CandidateRejected {
            Trigger::CandidateCheck
        } else {
            Trigger::Unavailable
        };
        diagnostics::ledger_failure(
            &self.ledger,
            Operation::PointSetBoolean,
            Some(self.input_costs.occurrences),
            Some(self.plan.dynamic_peak),
            error,
            trigger,
            request.map(|known| known.bytes),
        )
    }
}
