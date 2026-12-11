//! 仅验证准备区的自持事实；不冒充任何真实业务调用的事实来源或费用。

use cosmos_foundation::{Error, ErrorCode, ErrorStage};
use crate::facts::*;

pub(super) fn error(code: ErrorCode) -> ErrorFacts {
    ErrorFacts {
        error: Error { code, stage: Some(ErrorStage::CandidateConstruction), input_index: Some(u64::MAX) },
        stage_if_absent: MissingFact::NotApplicable,
        index_if_absent: MissingFact::Unavailable,
    }
}

pub(super) fn maximum(operation: Operation, with_plan: bool) -> TerminalFailureFacts {
    let n = || NumberFact::Known(u64::MAX);
    let resource = if with_plan {
        Resource::ObservedWithPlan {
            state: LedgerStateFact::ClosedWithResult, moment: SnapshotMoment::AfterCleanup,
            borrowed: u64::MAX, control: u64::MAX, used: u64::MAX, pending: u64::MAX,
            reserved: u64::MAX, high_water: u64::MAX, limit: u64::MAX,
            current_request: n(), planned_dynamic_peak: n(),
        }
    } else {
        Resource::Observed {
            state: LedgerStateFact::ClosedWithResult, moment: SnapshotMoment::AfterCleanup,
            borrowed: u64::MAX, control: u64::MAX, used: u64::MAX, pending: u64::MAX,
            reserved: u64::MAX, high_water: u64::MAX, limit: u64::MAX, current_request: n(),
        }
    };
    TerminalFailureFacts {
        original: error(ErrorCode::RepresentationCapacityExceeded), operation,
        module: Module::GraphProducer, site: Site::ResourceAdmission,
        position: Position::OriginalOccurrence(u64::MAX),
        trigger: Trigger::CheckedMultiplyOverflow { left: u64::MAX, right: u64::MAX },
        input: Input::NaturalPair {
            left_bits: n(), right_bits: n(), left_limbs: n(), right_limbs: n(),
            output_bit_limit: n(), output_slots: n(), initialized_slots: n(),
        },
        resource, publication: Publication::NotPublished,
        cleanup: Cleanup::ErrorReturned(error(ErrorCode::RepresentationCapacityExceeded)),
    }
}

pub(super) fn minimal() -> TerminalFailureFacts {
    TerminalFailureFacts {
        original: ErrorFacts {
            error: Error::new(ErrorCode::CandidateRejected),
            stage_if_absent: MissingFact::Unavailable,
            index_if_absent: MissingFact::NotApplicable,
        },
        operation: Operation::GraphRenumbering, module: Module::GraphOps,
        site: Site::Validation, position: Position::Unavailable,
        trigger: Trigger::Unavailable, input: Input::Unavailable,
        resource: Resource::Unavailable, publication: Publication::NotPublished,
        cleanup: Cleanup::NoStorageAcquired,
    }
}
