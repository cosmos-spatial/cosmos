use crate::{PrimitiveFragment, RationalCircleInput, RationalLineInput};

/// 支撑所在真实载体。直线允许非零重标度，几何序由不同端点隐式确定该直线。
#[derive(Clone, Copy)]
pub enum CanonicalCarrier<'a, 'n, 'd> {
    Line(RationalLineInput<'a, 'n, 'd>),
    Circle(RationalCircleInput<'a, 'n, 'd>),
}

impl<'a, 'n, 'd> From<PrimitiveFragment<'a, 'n, 'd>> for CanonicalCarrier<'a, 'n, 'd> {
    fn from(fragment: PrimitiveFragment<'a, 'n, 'd>) -> Self {
        match fragment {
            PrimitiveFragment::Segment { line, .. } => Self::Line(line),
            PrimitiveFragment::Arc { circle, .. } => Self::Circle(circle),
        }
    }
}
