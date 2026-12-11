//! 已发布普通线弧区域的精确相似变换及独立冻结核对。

mod atoms;
mod circles;
mod cost;
mod draft;
mod edges;
mod entry;
mod general;
mod incidence;
mod numeric;
mod output;
mod points;
mod split;
mod parameter;
mod translate;
mod uniform;

#[cfg(test)]
mod tests;

pub use cost::RegionSimilarityCost;
pub use entry::transform_published_region;
#[cfg(test)]
use entry::{borrowed_bytes, control, execute};
pub use parameter::{RegionSimilarity, SimilarityOrientation};
