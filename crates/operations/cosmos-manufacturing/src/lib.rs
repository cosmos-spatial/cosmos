#![no_std]
#![forbid(unsafe_code)]

//! 显式制造网格上的数值分类与固定弦圆心约束。

mod circle_centers;
mod grid;
mod grid_position;

pub use circle_centers::{LatticeCircleCenters, relative_lattice_circle_centers, relative_lattice_circle_centers_from_endpoints};
pub use grid::{GridLocationCapacity, ManufacturingGrid, grid_location_capacity, locate_grid_coordinate};
pub use grid_position::GridPosition;
