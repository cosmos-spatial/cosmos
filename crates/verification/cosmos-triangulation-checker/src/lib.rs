#![no_std]
#![forbid(unsafe_code)]

//! 核对实际 P0 站点、几何覆盖与局部空圆后发布独立三角网。

mod entry;
mod exact;
mod hull;
mod result;
mod sources;

pub use cosmos_triangulation::{CdtInput, MeshDimension, TriangulationCost};
pub use entry::{AccountedMaterialMesh, accounted_cdt_control, accounted_material_mesh, constrained_delaunay, delaunay};
pub use result::{Triangulation, TriangulationEdge, TriangulationTriangle, TriangleNeighbor, TriangleConstraint};

use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};

fn observe(cancel: CancellationToken<'_>) -> Result<()> {
    if cancel.is_cancelled() { return Err(Error::new(ErrorCode::Cancelled)); }
    Ok(())
}

fn rejected() -> Error { Error::new(ErrorCode::CandidateRejected) }
fn require(value: bool) -> Result<()> { if value { Ok(()) } else { Err(rejected()) } }
fn capacity() -> Error { Error::new(ErrorCode::RepresentationCapacityExceeded) }
