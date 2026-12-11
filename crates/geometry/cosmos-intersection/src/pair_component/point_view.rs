use crate::PointInput;
use cosmos_numeric::QuadraticRef;

/// 只借同一个精确点的视图。构造点的 `PointInput` 另需实际二次域资格。
pub struct RefinedPointView<'s>(pub(crate) RefinedPointValues<'s>);

pub(crate) enum RefinedPointValues<'s> {
    Borrowed(PointInput<'s, 's, 's>),
    Constructed([QuadraticRef<'s, 's, 's>; 2]),
}

impl RefinedPointView<'_> {
    pub fn point(&self) -> PointInput<'_, '_, '_> {
        match &self.0 {
            RefinedPointValues::Borrowed(point) => *point,
            RefinedPointValues::Constructed([x, y]) => PointInput { x, y },
        }
    }
}
