use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};

pub(crate) fn require(condition: bool) -> Result<()> {
    if condition { Ok(()) } else { Err(rejected()) }
}

pub(crate) fn rejected() -> Error {
    Error::new(ErrorCode::CandidateRejected)
}

pub(crate) fn overflow() -> Error {
    Error::new(ErrorCode::RepresentationCapacityExceeded)
}

pub(crate) fn observe(cancel: CancellationToken<'_>) -> Result<()> {
    if cancel.is_cancelled() { Err(Error::new(ErrorCode::Cancelled)) } else { Ok(()) }
}
