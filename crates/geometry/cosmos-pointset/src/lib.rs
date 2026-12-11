#![no_std]
#![forbid(unsafe_code)]

//! 构造、独立检查并发布 P0 整纳米点集。

mod construct;
mod entry;
mod orientation;
mod predicates;
mod segment_distance;
mod set_operation;

pub use cosmos_pointset_checker::{Point, PointSet, PointSetIndex, RawPoint32, RawPoint64};
pub use cosmos_pointset_checker::{PointBatch, PointSetOperation};
pub use entry::{
    create_point_set_i32, create_point_set_i32_with_cancellation, create_point_set_i64,
    create_point_set_i64_with_cancellation,
    create_point_set_with_outer_control,
};
pub use orientation::Orientation;
pub use predicates::{compare_squared_distance, compare_xy, on_closed_segment, orientation};
pub use segment_distance::{compare_point_segment_squared_distance,
    compare_segment_segment_quadrupled_squared_distance, compare_segment_segment_squared_distance};
pub use set_operation::{
    difference_point_sets, difference_point_sets_with_cancellation, intersect_point_sets,
    intersect_point_sets_with_cancellation, symmetric_difference_point_sets,
    symmetric_difference_point_sets_with_cancellation, unite_point_sets,
    unite_point_sets_with_cancellation,
    apply_point_set_operation_with_outer_control,
};
