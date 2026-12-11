use crate::{ExactPoint, PointInput};

/// 本批点幅值的两种借用来源，原始端点优先作为同点代表。
pub(super) enum PointGeometry<'o, 'a, 'n, 'd> {
    Original(PointInput<'a, 'n, 'd>),
    Constructed(ExactPoint<'o>),
}
