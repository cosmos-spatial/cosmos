use super::AlgebraicRegion;
use crate::{CancellationToken, Point, Result};
use cosmos_region_boundary_checker::{PublishedConvexInset, publish_convex_inset};
use core::mem::size_of;

mod result;
pub use result::ConvexInset;

pub(super) fn inset(vertices: &[Point], r: u32, cancel: CancellationToken<'_>) -> Result<ConvexInset> {
    inset_with_outer_control(vertices, r, cancel, 0)
}

/// 在保留原退化维度的同时登记调用方仍活的存储。
pub(crate) fn inset_with_outer_control(
    vertices: &[Point], r: u32, cancel: CancellationToken<'_>, outer: u64,
) -> Result<ConvexInset> {
    let control = size_of::<(
        [&[Point]; 3], [CancellationToken<'_>; 3], [Result<ConvexInset>; 3],
        [Result<AlgebraicRegion>; 2], [Result<PublishedConvexInset>; 3], u64,
    )>();
    let control = crate::bridge::with_control(outer, control)?;
    if r == 0 {
        return super::construct::publish(vertices, None, cancel, control).map(|region| ConvexInset::Area(AlgebraicRegion(region)));
    }
    Ok(match publish_convex_inset(vertices, r, cancel, control)? {
        PublishedConvexInset::Empty => ConvexInset::Empty,
        PublishedConvexInset::Point(point) => ConvexInset::Point(point),
        PublishedConvexInset::Segment(segment) => ConvexInset::Segment(segment),
        PublishedConvexInset::Area(region) => ConvexInset::Area(AlgebraicRegion(region)),
    })
}
