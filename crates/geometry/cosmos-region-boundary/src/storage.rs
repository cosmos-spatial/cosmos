use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};

/// 调用方按 `region_boundary_capacity` 预留并计量的独占、已初始化存储。
pub struct RegionBoundaryStorage<'o, 'w> {
    pub output: &'o mut [u64],
    pub workspace: &'w mut [u64],
}

pub(crate) const UNSET: u64 = u64::MAX;

pub(crate) fn observe(cancel: CancellationToken<'_>) -> Result<()> {
    if cancel.is_cancelled() {
        Err(Error::new(ErrorCode::Cancelled))
    } else {
        Ok(())
    }
}

pub(crate) fn capacity_error() -> Error {
    Error::new(ErrorCode::RepresentationCapacityExceeded)
}

pub(crate) fn invariant_error() -> Error {
    Error::new(ErrorCode::InternalInvariantViolation)
}

pub(crate) fn slot(index: usize) -> Result<u64> {
    u64::try_from(index).map_err(|_| capacity_error())
}

pub(crate) fn index(slot: u64) -> Result<usize> {
    usize::try_from(slot).map_err(|_| invariant_error())
}
