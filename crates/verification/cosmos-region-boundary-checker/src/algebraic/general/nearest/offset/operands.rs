use super::DistanceSource;
use crate::PublishedAlgebraicRegion;

/// 至少一侧为有已检闭圆盘外扩依据的有序输入。
#[derive(Clone, Copy)]
pub enum OffsetDistanceOperands<'a> {
    OffsetLeft(&'a PublishedAlgebraicRegion, DistanceSource<'a>),
    OffsetRight(DistanceSource<'a>, &'a PublishedAlgebraicRegion),
    Both(&'a PublishedAlgebraicRegion, &'a PublishedAlgebraicRegion),
}
