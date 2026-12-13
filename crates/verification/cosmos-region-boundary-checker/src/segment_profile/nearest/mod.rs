//! 先取已核验的零距分量，只有无交情形才需要正距候选排名。

mod among;
#[cfg(test)]
mod among_tests;
mod check;
mod entry;
mod minimum;
mod ranking;
mod result;
#[cfg(test)]
mod tests;

pub use among::{SegmentNearestSources, publish_segment_nearest_among};
pub(super) use check::winners;
pub use entry::publish_segment_nearest_positions;
pub use result::SegmentNearestPositions;
pub(super) use entry::sample_controls;
pub(super) use ranking::round_sample;
