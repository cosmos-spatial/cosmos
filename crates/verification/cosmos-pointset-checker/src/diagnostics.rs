use cosmos_foundation::{Error, ErrorCode, ErrorStage};
use cosmos_diagnostics::{
    Cleanup, ErrorFacts, Input, LedgerStateFact, MissingFact, Module, NumberFact, Operation,
    Position, Publication, Resource, Site, SnapshotMoment, TerminalFailureFacts, Trigger,
    report_terminal_failure,
};
use cosmos_runtime::{LedgerSnapshot, LedgerState, ResourceLedger};

use crate::{bounds::BYTE_LIMIT, point::COORDINATE_LIMIT};

pub(crate) fn coordinate_trigger((x, y): (i64, i64)) -> Trigger {
    Trigger::CoordinateRange {
        x,
        y,
        axis_limit: COORDINATE_LIMIT.unsigned_abs(),
    }
}

pub(crate) fn error_facts(error: Error) -> ErrorFacts {
    ErrorFacts {
        error,
        stage_if_absent: MissingFact::NotApplicable,
        index_if_absent: MissingFact::NotApplicable,
    }
}

fn observed(
    snapshot: LedgerSnapshot,
    dynamic_peak: Option<u64>,
    request: Option<u64>,
) -> Resource {
    let state = match snapshot.state {
        LedgerState::Open => LedgerStateFact::Open,
        LedgerState::Sealed => LedgerStateFact::Sealed,
        LedgerState::ClosedWithResult => LedgerStateFact::ClosedWithResult,
    };
    let current_request = request.map_or(NumberFact::NotApplicable, NumberFact::Known);
    let Some(dynamic_peak) = dynamic_peak else {
        return Resource::Observed {
            state,
            moment: SnapshotMoment::AfterCleanup,
            borrowed: snapshot.borrowed,
            control: snapshot.exit,
            used: snapshot.used,
            pending: snapshot.pending,
            reserved: snapshot.reserved,
            high_water: snapshot.high_water,
            limit: snapshot.limit,
            current_request,
        };
    };
    Resource::ObservedWithPlan {
        state,
        moment: SnapshotMoment::AfterCleanup,
        borrowed: snapshot.borrowed,
        control: snapshot.exit,
        used: snapshot.used,
        pending: snapshot.pending,
        reserved: snapshot.reserved,
        high_water: snapshot.high_water,
        limit: snapshot.limit,
        current_request,
        planned_dynamic_peak: NumberFact::Known(dynamic_peak),
    }
}

fn point_set_facts(
    operation: Operation,
    error: Error,
    rows: Option<u64>,
    trigger: Trigger,
    resource: Resource,
    cleanup: Cleanup,
) -> TerminalFailureFacts {
    TerminalFailureFacts {
        original: error_facts(error),
        operation,
        module: Module::PointSet,
        site: match error.stage {
            Some(ErrorStage::InputValidation) => Site::InputPreparation,
            Some(ErrorStage::ResourceAdmission) => Site::ResourceAdmission,
            Some(ErrorStage::CandidateConstruction) => Site::Construction,
            Some(ErrorStage::CandidateValidation) => Site::Validation,
            Some(ErrorStage::Commit) => Site::Commit,
            None => Site::Unavailable,
        },
        position: error
            .input_index
            .map_or(Position::NotApplicable, Position::OriginalOccurrence),
        trigger,
        input: Input::PointSet {
            points: rows.map_or(NumberFact::Unavailable, NumberFact::Known),
        },
        resource,
        publication: Publication::NotPublished,
        cleanup,
    }
}

pub(crate) fn budget_trigger(error: Error, requested: u64) -> Trigger {
    if error.code == ErrorCode::BudgetExceeded {
        Trigger::ByteBudget {
            requested: NumberFact::Known(requested),
            available: NumberFact::Known(BYTE_LIMIT),
        }
    } else {
        Trigger::Unavailable
    }
}

/// 此时本次候选及暂存已经归还，留下原始失败和封账后的真实账目。
pub(crate) fn ledger_failure(
    ledger: &ResourceLedger,
    operation: Operation,
    rows: Option<u64>,
    dynamic_peak: Option<u64>,
    error: Error,
    trigger: Trigger,
    bytes: Option<u64>,
) -> (TerminalFailureFacts, Error) {
    let sealed = ledger.seal();
    let cleanup = match sealed {
        Ok(()) => Cleanup::Completed,
        Err(cleanup_error) => Cleanup::ErrorReturned(error_facts(cleanup_error)),
    };
    let resource = observed(ledger.snapshot(), dynamic_peak, bytes);
    let facts = point_set_facts(operation, error, rows, trigger, resource, cleanup);
    let selected = if error.code == ErrorCode::Cancelled {
        sealed.err().unwrap_or(error)
    } else {
        error
    };
    (facts, selected)
}

pub(crate) fn invalid_point(error: Error, coords: (i64, i64)) -> Error {
    let facts = TerminalFailureFacts {
        original: error_facts(error),
        operation: Operation::PointCreate,
        module: Module::PointSet,
        site: Site::InputPreparation,
        position: Position::NotApplicable,
        trigger: coordinate_trigger(coords),
        input: Input::NotApplicable,
        resource: Resource::NotApplicable,
        publication: Publication::NotPublished,
        cleanup: Cleanup::NoStorageAcquired,
    };
    report(facts)
}

pub(crate) fn invalid_index(position: Position, count: u64) -> Error {
    let facts = TerminalFailureFacts {
        original: error_facts(Error::new(ErrorCode::ResultIndexOutOfRange)),
        operation: Operation::PointSetRead,
        module: Module::PointSet,
        site: Site::ResultRead,
        position,
        trigger: Trigger::NotApplicable,
        input: Input::PointSet {
            points: NumberFact::Known(count),
        },
        resource: Resource::NotApplicable,
        publication: Publication::Published,
        cleanup: Cleanup::NoStorageAcquired,
    };
    report(facts)
}

pub(crate) fn report(facts: TerminalFailureFacts) -> Error {
    let _ = report_terminal_failure(&facts);
    facts.original.error
}
