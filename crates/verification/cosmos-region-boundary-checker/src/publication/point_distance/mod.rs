//! 从已发布材料计算并核验整纳米点的全部最近材料。

mod canonical;
mod arc;
mod certify;
mod components;
mod entry;
mod evaluate;
mod exterior;
mod polar;
mod result;
mod scope;
mod store;
mod support;
mod target;
mod verify;

pub use arc::NearestArc;
pub use entry::{distance_to_published_boundary, distance_to_published_region};
pub use result::{IndexedPointRegionDistances, NearestMaterial, PointRegionDistance, PointRegionDistanceCost, PointRegionDistances};
