use super::geometry::rational;
use crate::overlap_preflight::invalid;
use cosmos_foundation::Result;
use cosmos_numeric::{QuadraticBranch, RadicalRef, RationalRef};

/// 同一水平线与载体的准确根。圆心仍借输入，计算分量只借本次输出。
pub(super) enum Roots<'a, 'o> {
    Empty,
    Line(RationalRef<'o, 'o>),
    Circle(&'a RationalRef<'a, 'a>, RationalRef<'o, 'o>),
}

impl Roots<'_, '_> {
    pub(super) fn branches(&self) -> &[Option<QuadraticBranch>] {
        match self {
            Self::Empty => &[],
            Self::Line(_) => &[None],
            Self::Circle(..) => &[
                Some(QuadraticBranch::Negative),
                Some(QuadraticBranch::Positive),
            ],
        }
    }

    pub(super) fn x(&self, branch: Option<QuadraticBranch>) -> Result<RadicalRef<'_, '_, '_>> {
        match (self, branch) {
            (Self::Line(x), None) => Ok(rational(x)),
            (Self::Circle(h, d), Some(branch)) => RadicalRef::new(h, branch, d),
            _ => Err(invalid()),
        }
    }
}
