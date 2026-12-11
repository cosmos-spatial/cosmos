//! 从已检分量键派生稳定编号与拓扑引用。

mod capacity;
mod map;
mod result;
mod run;

pub use capacity::{
    RegionBoundaryNumberingCapacity, RegionBoundaryNumberingStorage, region_boundary_numbering_capacity,
};
pub use result::{
    RegionBoundaryNumbering, StableRegionBoundaryComponent, StableRegionBoundaryEdge,
    StableRegionBoundaryWalk,
};
pub use run::build_region_boundary_numbering;
