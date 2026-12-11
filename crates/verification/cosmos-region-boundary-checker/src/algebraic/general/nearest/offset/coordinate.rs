use crate::algebraic::AlgebraicScalarView;

/// 一个确切纳米坐标，或原坐标沿同一有向单位线作整纳米位移后的值。
#[derive(Clone, Copy)]
pub enum OffsetNearestCoordinate<'a> {
    Original(AlgebraicScalarView<'a>),
    /// `origin + radius_nm * (toward − origin) / √source_squared_distance`。
    /// 根取正支，源平方距严格为正，两个轴共享同一根。
    Shifted {
        origin: AlgebraicScalarView<'a>,
        toward: AlgebraicScalarView<'a>,
        source_squared_distance: AlgebraicScalarView<'a>,
        radius_nm: u32,
    },
}
