#![no_std]
#![forbid(unsafe_code)]

//! 从已检二维材料提取规范边界，并派生两区域普通交的维度、接触曲段和孤立点候选。

mod capacity;
mod component_keys;
mod component_kind;
mod components;
mod contact_curves;
pub mod disk_contacts;
mod disk_contact_kind;
mod intersection;
mod intersection_dimension;
mod isolated_contacts;
mod numbering;
mod partition;
mod result;
pub mod round_segment_clearance;
pub mod round_components;
pub mod scene;
pub mod arc_profile;
pub mod clearance_bounds;
pub mod clearance_feet;
pub mod foot_coordinate;
mod clearance_foot_kind;
pub use clearance_foot_kind::ClearanceFootKind;
pub mod clearance_grid;
pub mod clearance_location;
pub mod clearance_map;
pub mod route_hits;
pub mod route_margin;
pub mod route_profile;
pub mod clearance_nearest;
pub mod clearance_ratio;
mod clearance_support;
pub use clearance_support::ClearanceSupport;
pub mod clearance_window;
pub mod segment_profile;
mod run;
mod storage;
mod walk_starts;
mod walks;
pub mod window_clip;
pub mod line_frame;
pub mod line_projection;
pub mod line_section;
pub mod cross_profile;
pub mod orthogonal_strips;
pub mod inset;
pub mod polygon_sum;

pub use capacity::{RegionBoundaryCapacity, region_boundary_capacity};
pub use component_keys::{
    RegionBoundaryComponentKey, RegionBoundaryComponentKeys, RegionBoundaryComponentKeysCapacity,
    RegionBoundaryComponentKeysStorage, build_region_boundary_component_keys,
    region_boundary_component_keys_capacity,
};
pub use component_kind::RegionComponentKind;
pub use contact_curves::visit_contact_curve_candidates;
pub use disk_contact_kind::DiskContactKind;
pub use intersection::region_intersection_dimension;
pub use intersection_dimension::RegionIntersectionDimension;
pub use isolated_contacts::visit_isolated_contact_candidates;
pub use numbering::{
    RegionBoundaryNumbering, RegionBoundaryNumberingCapacity, RegionBoundaryNumberingStorage,
    StableRegionBoundaryComponent, StableRegionBoundaryEdge, StableRegionBoundaryWalk,
    build_region_boundary_numbering, region_boundary_numbering_capacity,
};
pub use partition::{
    CanonicalLineComparison, CanonicalRegionBoundary, CanonicalRegionBoundaryEdge, CanonicalRegionBoundaryEdgeKey,
    RegionBoundaryGeometry, RegionBoundaryPartitionCapacity, RegionBoundaryPartitionStorage,
    partition_region_boundary, region_boundary_partition_capacity,
};
pub use result::{ArrangementRegionBoundary, RegionBoundaryEdge, RegionBoundaryWalk};
pub use run::extract_region_boundary;
pub use storage::RegionBoundaryStorage;
pub use walk_starts::{
    RegionBoundaryWalkStarts, RegionBoundaryWalkStartsCapacity, RegionBoundaryWalkStartsStorage,
    region_boundary_walk_starts_capacity, select_region_boundary_walk_starts,
};
