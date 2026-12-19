/// 单份投影或实际截面的最小宽度查询范围。
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ProjectionWidthKind {
    /// 全部具有正长度的占用区间。单点不参选。
    Occupied,
    /// 相邻占用之间的有界开间隙。孤立点分隔两侧间隙。
    InternalGap,
}
