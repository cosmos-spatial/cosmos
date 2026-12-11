use core::cell::Cell;

use cosmos_foundation::{CancellationState, CancellationToken, Error, ErrorCode, ErrorStage, Result};
use cosmos_diagnostics::{NumberFact, Operation, TerminalFailureFacts, Trigger};
use cosmos_memory::{BufferElement, BufferLayout, Building};
use cosmos_runtime::{BudgetedBuffer, LedgerState, ResourceLedger};

use crate::{
    PointBatch,
    bounds::{BYTE_LIMIT, CHUNK, InputLayout, POINT_LIMIT, Plan, at, capacity, count64, observe},
    control::PREPARATION,
    diagnostics::{self, budget_trigger},
    point,
    request::RequestFailure,
};

/// Checker 签发的本批 P0 准入。私有字段绑定真实借用、唯一账目及取消状态。
/// Producer 通过受限入口取得工作区，借用及预留仅由准入路径建立。
pub struct PointSetAdmission<'a> {
    pub(crate) source: PointBatch<'a>,
    pub(crate) ledger: ResourceLedger,
    pub(crate) cancel: CancellationToken<'a>,
    plan: Plan,
    count: u64,
    failed_request: Cell<Option<RequestFailure>>,
}

impl<'a> PointSetAdmission<'a> {
    /// 入口先观察取消，随后建立准备固定预留。依次核对规模、布局和预算、扫描
    /// 原始坐标，最后在同一账目取得完整阶段预留并核验。时间 O(n)，无动态申请。
    pub fn admit(
        source: PointBatch<'a>,
        cancellation: Option<&'a CancellationState>,
    ) -> Result<Self> {
        Self::admit_with_outer_control(source, cancellation, 0)
    }

    /// 在准备和完整并存峰值中保留仍存活的调用方受控费用。
    pub fn admit_with_outer_control(
        source: PointBatch<'a>,
        cancellation: Option<&'a CancellationState>,
        outer: u64,
    ) -> Result<Self> {
        let cancel = cancellation.map_or(CancellationToken::empty(), CancellationState::token);
        observe(cancel, ErrorStage::InputValidation)?;
        let preparation = PREPARATION.checked_add(outer)
            .ok_or_else(|| at(ErrorStage::ResourceAdmission)(capacity()))?;
        let ledger = ResourceLedger::new(0, preparation, preparation, BYTE_LIMIT)?;
        let rows = count64(source.len()).map_err(|error| {
            preparation_failure(
                &ledger,
                None,
                None,
                at(ErrorStage::InputValidation)(error),
                Trigger::Unavailable,
            )
        })?;
        let early = |error, trigger| preparation_failure(&ledger, Some(rows), None, error, trigger);
        if rows > POINT_LIMIT {
            let error = at(ErrorStage::InputValidation)(Error::new(ErrorCode::InputSizeExceeded));
            let trigger = Trigger::ElementCount {
                actual: NumberFact::Known(rows),
                allowed: NumberFact::Known(POINT_LIMIT),
            };
            return Err(early(error, trigger));
        }
        let layout = InputLayout::new(source, rows, cancellation)
            .map_err(|error| early(at(ErrorStage::InputValidation)(error), Trigger::Unavailable))?;

        let stage = ErrorStage::ResourceAdmission;
        observe(cancel, stage).map_err(|error| early(error, Trigger::Unavailable))?;
        let prepared = layout
            .borrowed
            .checked_add(preparation)
            .ok_or_else(|| early(at(stage)(capacity()), Trigger::Unavailable))?;
        ledger
            .extend_preparation(layout.borrowed, preparation, prepared)
            .map_err(|error| early(at(stage)(error), budget_trigger(error, prepared)))?;
        let plan = Plan::new(layout, rows, outer)
            .map_err(|error| early(at(stage)(error), Trigger::Unavailable))?;
        if plan.total > BYTE_LIMIT {
            let error = at(stage)(Error::new(ErrorCode::BudgetExceeded));
            return Err(preparation_failure(
                &ledger,
                Some(rows),
                Some(plan),
                error,
                budget_trigger(error, plan.total),
            ));
        }
        let admission = Self {
            source,
            ledger,
            cancel,
            plan,
            count: rows,
            failed_request: Cell::new(None),
        };
        admission.check_coordinates()?;
        admission.reserve_and_check()?;
        Ok(admission)
    }

    fn check_coordinates(&self) -> Result<()> {
        let stage = ErrorStage::InputValidation;
        observe(self.cancel, stage).map_err(|error| self.fail(error))?;
        for index in 0..self.source.len() {
            if index != 0 && index % CHUNK == 0 {
                observe(self.cancel, stage).map_err(|error| self.fail(error))?;
            }
            let coords = self
                .coordinates(index)
                .map_err(|error| self.fail(at(stage)(error)))?;
            if !point::in_range(coords) {
                let index = count64(index).map_err(|error| self.fail(at(stage)(error)))?;
                let error = Error {
                    code: ErrorCode::CoordinateOutOfRange,
                    stage: Some(stage),
                    input_index: Some(index),
                };
                let trigger = diagnostics::coordinate_trigger(coords);
                let (facts, selected) = self.failure_facts(error, trigger, None);
                diagnostics::report(facts);
                return Err(selected);
            }
        }
        Ok(())
    }

    fn reserve_and_check(&self) -> Result<()> {
        let stage = ErrorStage::ResourceAdmission;
        observe(self.cancel, stage).map_err(|error| self.fail(error))?;
        self.ledger
            .extend_preparation(self.plan.borrowed, self.plan.fixed, self.plan.total)
            .map_err(|error| {
                let (facts, selected) = self.failure_facts(
                    at(stage)(error),
                    budget_trigger(error, self.plan.total),
                    None,
                );
                diagnostics::report(facts);
                selected
            })?;
        let actual = self.ledger.snapshot();
        // 真实同批账目由完整坐标扫描转入正式阶段，签发后工作区才可申请。
        let valid = actual.state == LedgerState::Open
            && actual.borrowed == self.plan.borrowed
            && actual.exit == self.plan.fixed
            && actual.used == actual.exit
            && actual.pending == 0
            && actual.reserved == self.plan.total
            && actual.limit == BYTE_LIMIT;
        if !valid {
            return Err(self.fail(at(stage)(Error::new(ErrorCode::InternalInvariantViolation))));
        }
        Ok(())
    }

    /// 实际已准入的原始点数，包含重复点。
    pub fn len(&self) -> u64 {
        self.count
    }

    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    /// 从同一批真实记录中按值读取坐标。位置为原始序号，O(1)。
    pub fn coordinates(&self, index: usize) -> Result<(i64, i64)> {
        self.source
            .coordinates(index)
            .ok_or_else(|| Error::new(ErrorCode::InternalInvariantViolation))
    }

    /// 取得一列与本批去重前规模相同的 u64 排序工作区，申请前锁定完整容量。
    pub fn sort_buffer(&self) -> Result<BudgetedBuffer<'_, u64, Building>> {
        self.allocate(self.plan.sort_layout, ErrorStage::CandidateConstruction)
    }

    pub(crate) fn allocate<T: BufferElement>(
        &self,
        layout: BufferLayout<T>,
        stage: ErrorStage,
    ) -> Result<BudgetedBuffer<'_, T, Building>> {
        BudgetedBuffer::try_allocate(&self.ledger, layout).map_err(|error| {
            self.capture_request_error(at(stage)(error), layout.allocation_bytes())
        })
    }

    pub(crate) fn capture_request_error(&self, error: Error, bytes: u64) -> Error {
        self.failed_request.set(RequestFailure::capture(
            error,
            bytes,
            self.ledger.snapshot(),
        ));
        error
    }

    pub(crate) fn shared_bytes(&self) -> u64 {
        self.plan.shared_bytes
    }

    /// 取得本批绑定的同一取消状态；不授予复位或发布权限。
    pub fn cancellation(&self) -> CancellationToken<'a> {
        self.cancel
    }

    /// 所有暂存已结束后封账并报告一次，保留原业务失败及实际申请点事实。
    pub fn fail(&self, error: Error) -> Error {
        let (facts, selected) = self.finish_failure(error);
        diagnostics::report(facts);
        selected
    }

    pub(crate) fn finish_failure(&self, error: Error) -> (TerminalFailureFacts, Error) {
        let request = self
            .failed_request
            .take()
            .filter(|request| request.matches(error));
        let trigger = if let Some(known) = request {
            known.trigger()
        } else if error.code == ErrorCode::CandidateRejected {
            Trigger::CandidateCheck
        } else {
            Trigger::Unavailable
        };
        self.failure_facts(error, trigger, request.map(|known| known.bytes))
    }

    fn failure_facts(
        &self,
        error: Error,
        trigger: Trigger,
        bytes: Option<u64>,
    ) -> (TerminalFailureFacts, Error) {
        failure_facts(
            &self.ledger,
            Some(self.count),
            Some(self.plan),
            error,
            trigger,
            bytes,
        )
    }

    pub(crate) fn check_count(&self, count: u64) -> Result<()> {
        if count > self.count {
            return Err(at(ErrorStage::CandidateConstruction)(capacity()));
        }
        Ok(())
    }
}

fn preparation_failure(
    ledger: &ResourceLedger,
    rows: Option<u64>,
    plan: Option<Plan>,
    error: Error,
    trigger: Trigger,
) -> Error {
    let (facts, selected) = failure_facts(ledger, rows, plan, error, trigger, None);
    diagnostics::report(facts);
    selected
}

fn failure_facts(
    ledger: &ResourceLedger,
    rows: Option<u64>,
    plan: Option<Plan>,
    error: Error,
    trigger: Trigger,
    bytes: Option<u64>,
) -> (TerminalFailureFacts, Error) {
    diagnostics::ledger_failure(
        ledger,
        Operation::PointSetBuild,
        rows,
        plan.map(|value| value.dynamic_peak),
        error,
        trigger,
        bytes,
    )
}
