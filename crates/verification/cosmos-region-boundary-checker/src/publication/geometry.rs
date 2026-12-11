use super::{RegionPoint, RegionRational, numbers::Record};
use crate::error::rejected;
use cosmos_foundation::Result;
use cosmos_intersection::{ArcDirection, FragmentInputLimbs};

/// 有序边端联合真实载体定义闭线段或解析圆弧。保留源坐标系、单位和全部规范幅值。
#[derive(Clone, Copy)]
pub enum PublishedRegionGeometry<'a> {
    /// 直线 ax + by + c = 0。
    Segment { a: RegionRational<'a>, b: RegionRational<'a>, c: RegionRational<'a> },
    /// 沿指定方向首次到达终点的弧，圆方程为 (x-h)² + (y-k)² = radius_squared。
    Arc {
        h: RegionRational<'a>,
        k: RegionRational<'a>,
        radius_squared: RegionRational<'a>,
        direction: ArcDirection,
    },
}

impl<'a> PublishedRegionGeometry<'a> {
    pub(super) fn fragment_input(self, endpoints: [RegionPoint<'a>; 2]) -> FragmentInputLimbs<'a> {
        let (coefficients, arc_direction) = match self {
            Self::Segment { a, b, c } => ([a, b, c], None),
            Self::Arc { h, k, radius_squared, direction } => ([h, k, radius_squared], Some(direction)),
        };
        FragmentInputLimbs {
            coefficients: coefficients.map(Into::into),
            endpoints: endpoints.map(|point| point.0.map(Into::into)),
            arc_direction,
        }
    }
}

impl<'a> Record<'a> {
    pub(super) fn geometry(&mut self) -> Result<PublishedRegionGeometry<'a>> {
        let kind = self.word()?;
        let [a, b, c] = [self.rational()?, self.rational()?, self.rational()?];
        match kind {
            0 => Ok(PublishedRegionGeometry::Segment { a, b, c }),
            1 | 2 => Ok(PublishedRegionGeometry::Arc {
                h: a, k: b, radius_squared: c,
                direction: if kind == 1 { ArcDirection::Clockwise } else { ArcDirection::Counterclockwise },
            }),
            _ => Err(rejected()),
        }
    }
}
