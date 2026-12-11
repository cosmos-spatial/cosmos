use crate::{Point, Region, RegionPoint, WirePoint, WireSet};
use cosmos_region_boundary_checker::DistanceSource;

/// 参加精确最近点对量测的闭几何。位置以纳米计。
#[derive(Clone, Copy)]
pub enum DistanceGeometry<'a> {
    /// 整纳米点。
    Point(Point),
    /// 有限闭线段与解析圆弧的支撑。
    Wire(&'a WireSet),
    /// 可带孔的普通闭材料。
    Region(&'a Region),
    /// 例如普通区域求交产出的精确点。两轴须在同一有理域或实二次域。
    RegionPoint(RegionPoint<'a>),
    /// 例如普通线集求交产出的精确点。两轴须在同一有理域或实二次域。
    WirePoint(WirePoint<'a>),
}

impl<'a> DistanceGeometry<'a> {
    pub(crate) fn source(self) -> DistanceSource<'a> {
        match self {
            Self::Point(point) => DistanceSource::Point(point),
            Self::Wire(wire) => DistanceSource::Wire(&wire.0),
            Self::Region(region) => DistanceSource::Region(&region.0),
            Self::RegionPoint(point) => DistanceSource::RegionPoint(point),
            Self::WirePoint(point) => DistanceSource::WirePoint(point),
        }
    }
}
