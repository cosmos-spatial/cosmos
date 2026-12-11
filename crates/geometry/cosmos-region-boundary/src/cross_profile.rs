//! 按已发布圆弧和水平段的对称投影做跨来源切分。候选不携带签发权。

mod bands;
mod boundary;
mod connect;
mod curve;
mod numbering;
mod projection;

pub use bands::{Band, SourcePair, visit_pairs};
pub use boundary::{BoundaryEdge, Vertex, build_boundary};
pub use connect::{Endpoint, connect_boundary};
pub use curve::{Curve, ProfileSide};
pub use numbering::{ComponentSlot, NumberedBoundary, NumberedEdge, NumberingWork, WalkSlot, number};
pub(crate) use numbering::number_by;
pub use projection::{Contour, DirectedEdge, Projection, recognize_contour, validate_projection};
