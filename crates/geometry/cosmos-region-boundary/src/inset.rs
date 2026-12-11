//! 凸材料闭圆盘内缩的有理法向包络及有限根式。
mod cut;
mod envelope;
mod line;
mod number;
mod projection;
mod sweep;
pub use cut::Cut;
pub use envelope::{Envelope, build_envelope};
pub use line::Line;
pub use number::{Coordinate, Exact};
pub use projection::Projection;
pub use sweep::{project, visit_active};
