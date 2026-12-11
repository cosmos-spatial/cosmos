use cosmos_api::ErrorCode;

pub(crate) type Status = u32;
pub(crate) type Result<T> = std::result::Result<T, Status>;

pub(crate) const OK: Status = 0;
pub(crate) const ARGUMENT: Status = 1;
pub(crate) const COORDINATE: Status = 2;
pub(crate) const LIMIT: Status = 3;
pub(crate) const BUDGET: Status = 4;
pub(crate) const ALLOCATION: Status = 5;
pub(crate) const GEOMETRY: Status = 6;
pub(crate) const HANDLE: Status = 7;
pub(crate) const RANGE: Status = 8;
pub(crate) const INTERNAL: Status = 9;
pub(crate) const PANIC: Status = 10;
pub(crate) const CLOSED: Status = 11;
pub(crate) const CANCELLED: Status = 12;

pub(crate) fn kernel(error: cosmos_api::Error) -> Status {
    match error.code {
        ErrorCode::CoordinateOutOfRange => COORDINATE,
        ErrorCode::ContractMismatch => ARGUMENT,
        ErrorCode::InputSizeExceeded | ErrorCode::RepresentationCapacityExceeded => LIMIT,
        ErrorCode::BudgetExceeded => BUDGET,
        ErrorCode::AllocationFailed => ALLOCATION,
        ErrorCode::CandidateRejected => GEOMETRY,
        ErrorCode::ResultIndexOutOfRange => RANGE,
        ErrorCode::Cancelled => CANCELLED,
        ErrorCode::InternalInvariantViolation => INTERNAL,
    }
}
