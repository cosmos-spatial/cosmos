use super::{Coordinate, Exact, Line, line::invariant};
use cosmos_foundation::Result;
use core::cmp::Ordering;

/// 有限横坐标见证。交点由实际源线路对构成，竖界为原投影极值所在的单位法向。
#[derive(Clone, Copy, Debug)]
pub enum Cut {
    Vertical(Line),
    Crossing(Line, Line),
}

impl Cut {
    pub fn x(self, r: u32) -> Result<Coordinate> {
        match self {
            Self::Vertical(line) => Ok(Coordinate::integer(line.vertical_x(r)?)),
            Self::Crossing(a, b) => a.intersection(b, r).map(|p| p[0]).ok_or_else(invariant),
        }
    }

    pub fn point(self, fallback: Line, r: u32) -> Result<[Coordinate; 2]> {
        let (a, b) = match self {
            Self::Vertical(a) => (a, fallback),
            Self::Crossing(a, b) => (a, b),
        };
        a.intersection(b, r).ok_or_else(invariant)
    }

    /// 在见证横坐标处比较上界减下界。选同一真实折点代入对侧半平面；
    /// 竖界时先和下支相交，整个检查最多三个根。
    pub fn gap(self, lower: Line, upper: Line, r: u32, exact: &mut Exact<'_, '_>) -> Result<Ordering> {
        let opposite = match self {
            Self::Crossing(a, _) if a.side() < 0 => lower,
            _ => upper,
        };
        opposite.at_point(self.point(lower, r)?, r, exact)
    }
}
