use cosmos_pointset_checker::Point;

/// 按同次批量定位的实际位置选择分量。重复点和同一分量的多个点只选一次。
/// 点与材料在同一坐标系内，不接受其他报告给出的编号。
#[derive(Clone, Copy)]
pub enum RegionSeedSelection<'a> {
    /// 以开材料内部的点取各自所在开分量的闭包。
    Interiors(&'a [Point]),
    /// 内部或真实边界点所在的闭材料分量，保留只在一点相接的部分。
    Closed(&'a [Point]),
    /// 有界补集内点所在孔的闭包，不含孔内材料岛的开内部。
    Holes(&'a [Point]),
    /// 保留原材料并填入给定内点所选的孔。
    FillHoles(&'a [Point]),
    /// 保留原材料并填入全部有界孔，无需点数组。
    FillAllHoles,
}

impl<'a> RegionSeedSelection<'a> {
    pub(super) fn points(self) -> &'a [Point] {
        match self {
            Self::Interiors(p) | Self::Closed(p) | Self::Holes(p) | Self::FillHoles(p) => p,
            Self::FillAllHoles => &[],
        }
    }
}
