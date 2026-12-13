//! 解析圆弧行程与点、闭片段或整圆圆周的单阈值三态分段。

mod constraints;
mod entry;
mod partition;
mod result;

pub(crate) use constraints::{endpoints, expected_chart};
pub(crate) use entry::{checked_profile, constant, controls, with_workspace};
pub use entry::publish_arc_clearance_profile;
pub(crate) use result::{CheckedArcProfile, MAX_KNOTS};
pub use result::{ArcClearanceKnot, ArcClearanceParameter, ArcClearanceProfile, ArcParameterParts};
