#![no_std]
#![forbid(unsafe_code)]

//! P0 有限站点的三角网候选。发布权在独立 Checker。

mod arena;
mod candidate;
mod cdt;
mod divide;
mod geometry;
mod snapshot;

pub use candidate::{Candidate, CandidateEdge, CandidateTriangle, MeshDimension, TriangulationCost, delaunay, control_bytes};
pub use cdt::{cdt, CdtInput};
pub use geometry::{incircle, orientation, point_key};

use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};

/// 顶点号、边号、三角号表示各自不相交的索引域。缺项只用此值。
pub const NONE: u32 = u32::MAX;

fn observe(cancel: CancellationToken<'_>) -> Result<()> {
    if cancel.is_cancelled() { return Err(Error::new(ErrorCode::Cancelled)); }
    Ok(())
}

fn invariant() -> Error { Error::new(ErrorCode::InternalInvariantViolation) }
fn capacity() -> Error { Error::new(ErrorCode::RepresentationCapacityExceeded) }
fn mismatch() -> Error { Error::new(ErrorCode::ContractMismatch) }
