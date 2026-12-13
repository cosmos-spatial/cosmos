/// 正宽圆端材料为闭支撑与闭圆盘的 Minkowski 和，含点、直段、有向圆弧和整圆。
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum RoundSegmentPlacement {
    /// 直径为零。
    Empty,
    /// 整项闭材料严格在目标开内部。
    StrictlyInside,
    /// 全部被目标包覆且触及目标边界。
    CoveredWithContact,
    /// 开内部同时包含目标的内点与外点，含吞入整孔或整岛。
    Straddles,
    /// 有公共点，无共同内部。
    Touches,
    /// 正宽材料与目标没有公共点。
    Disjoint,
}
