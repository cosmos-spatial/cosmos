//! 原 Error 分类的穷尽静态映射；不增设数值来源。

use cosmos_foundation::{ErrorCode, ErrorStage};
use crate::facts::MissingFact;
use super::{storage::EnumText, text::*};

/// 穷尽返回静态中文和限定名；时间及额外空间 O(1)，无运行期初始化。
pub(crate) fn map_error_code(value: ErrorCode) -> EnumText {
    match value {
        ErrorCode::CoordinateOutOfRange => EnumText { chinese: ERROR_CODE_COORDINATE_OUT_OF_RANGE_ZH, qualified: ERROR_CODE_COORDINATE_OUT_OF_RANGE_Q },
        ErrorCode::ContractMismatch => EnumText { chinese: ERROR_CODE_CONTRACT_MISMATCH_ZH, qualified: ERROR_CODE_CONTRACT_MISMATCH_Q },
        ErrorCode::InputSizeExceeded => EnumText { chinese: ERROR_CODE_INPUT_SIZE_EXCEEDED_ZH, qualified: ERROR_CODE_INPUT_SIZE_EXCEEDED_Q },
        ErrorCode::RepresentationCapacityExceeded => EnumText { chinese: ERROR_CODE_REPRESENTATION_CAPACITY_EXCEEDED_ZH, qualified: ERROR_CODE_REPRESENTATION_CAPACITY_EXCEEDED_Q },
        ErrorCode::BudgetExceeded => EnumText { chinese: ERROR_CODE_BUDGET_EXCEEDED_ZH, qualified: ERROR_CODE_BUDGET_EXCEEDED_Q },
        ErrorCode::AllocationFailed => EnumText { chinese: ERROR_CODE_ALLOCATION_FAILED_ZH, qualified: ERROR_CODE_ALLOCATION_FAILED_Q },
        ErrorCode::Cancelled => EnumText { chinese: ERROR_CODE_CANCELLED_ZH, qualified: ERROR_CODE_CANCELLED_Q },
        ErrorCode::CandidateRejected => EnumText { chinese: ERROR_CODE_CANDIDATE_REJECTED_ZH, qualified: ERROR_CODE_CANDIDATE_REJECTED_Q },
        ErrorCode::InternalInvariantViolation => EnumText { chinese: ERROR_CODE_INTERNAL_INVARIANT_VIOLATION_ZH, qualified: ERROR_CODE_INTERNAL_INVARIANT_VIOLATION_Q },
        ErrorCode::ResultIndexOutOfRange => EnumText { chinese: ERROR_CODE_RESULT_INDEX_OUT_OF_RANGE_ZH, qualified: ERROR_CODE_RESULT_INDEX_OUT_OF_RANGE_Q },
    }
}

/// 穷尽返回静态中文和限定名；时间及额外空间 O(1)，无运行期初始化。
pub(crate) fn map_error_stage(value: ErrorStage) -> EnumText {
    match value {
        ErrorStage::InputValidation => EnumText { chinese: ERROR_STAGE_INPUT_VALIDATION_ZH, qualified: ERROR_STAGE_INPUT_VALIDATION_Q },
        ErrorStage::ResourceAdmission => EnumText { chinese: ERROR_STAGE_RESOURCE_ADMISSION_ZH, qualified: ERROR_STAGE_RESOURCE_ADMISSION_Q },
        ErrorStage::CandidateConstruction => EnumText { chinese: ERROR_STAGE_CANDIDATE_CONSTRUCTION_ZH, qualified: ERROR_STAGE_CANDIDATE_CONSTRUCTION_Q },
        ErrorStage::CandidateValidation => EnumText { chinese: ERROR_STAGE_CANDIDATE_VALIDATION_ZH, qualified: ERROR_STAGE_CANDIDATE_VALIDATION_Q },
        ErrorStage::Commit => EnumText { chinese: ERROR_STAGE_COMMIT_ZH, qualified: ERROR_STAGE_COMMIT_Q },
    }
}

/// 缺失与不适用保持不同文字；不以零代替缺失。
pub(crate) fn map_missing(value: MissingFact) -> &'static [u8] {
    match value {
        MissingFact::Unavailable => UNAVAILABLE,
        MissingFact::NotApplicable => NOT_APPLICABLE,
    }
}
