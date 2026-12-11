//! 在同一冻结几何上定位整纳米查询点，结果只携带原序三态。

mod batch;
mod circle_boxes;
mod edges;
mod entry;
mod levels;
mod linear;
mod native;
mod rational_circle;
mod raw_contours;
mod result;

pub use entry::{locate_region, locate_region_batch};
pub use raw_contours::locate_filled_contours_batch;
pub use result::{RegionPointLocation, RegionPointLocationCost, RegionPointLocations};
pub(crate) use entry::{control, one, populate};
pub(crate) use linear::scan_edges;
pub(crate) use circle_boxes::morton_key;
