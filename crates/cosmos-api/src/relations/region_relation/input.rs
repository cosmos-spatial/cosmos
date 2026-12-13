use crate::{AlgebraicRegion, Region};
use cosmos_region_boundary_checker::PublishedRegionRef;

/// 一份已发布的二维正则闭材料。关系查询允许两侧分别选用任一表示。
#[derive(Clone, Copy)]
pub enum RegionRef<'a> {
    Ordinary(&'a Region),
    Algebraic(&'a AlgebraicRegion),
}

impl<'a> From<&'a Region> for RegionRef<'a> {
    fn from(value: &'a Region) -> Self { Self::Ordinary(value) }
}

impl<'a> From<&'a AlgebraicRegion> for RegionRef<'a> {
    fn from(value: &'a AlgebraicRegion) -> Self { Self::Algebraic(value) }
}

impl<'a> RegionRef<'a> {
    pub(crate) fn published(self) -> PublishedRegionRef<'a> {
        match self {
            Self::Ordinary(r) => PublishedRegionRef::Legacy(&r.0),
            Self::Algebraic(r) => PublishedRegionRef::Algebraic(&r.0),
        }
    }
}
