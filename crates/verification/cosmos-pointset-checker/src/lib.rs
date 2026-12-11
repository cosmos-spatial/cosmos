#![no_std]
#![forbid(unsafe_code)]

//! P0 整纳米点集的有权准入、独立检查和不可变结果。

mod admission;
mod batch;
mod bounds;
mod candidate;
mod check;
mod control;
mod diagnostics;
mod index;
mod point;
mod raw;
mod request;
mod result;
mod set_admission;
mod set_candidate;
mod set_check;
mod set_control;
mod set_operation;

pub use admission::PointSetAdmission;
pub use batch::PointBatch;
pub use candidate::{CheckedPointSet, PointSetCandidate};
pub use index::PointSetIndex;
pub use point::Point;
pub use raw::{RawPoint32, RawPoint64};
pub use result::PointSet;
pub use set_admission::PointSetOperationAdmission;
pub use set_candidate::{CheckedPointSetOperation, PointSetOperationCandidate};
pub use set_operation::PointSetOperation;
