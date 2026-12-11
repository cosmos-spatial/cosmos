/// 已检材料区域的开集分量类型。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RegionComponentKind {
    /// 材料内部。
    Interior,
    /// 唯一的无界补集分量。
    Exterior,
    /// 有界补集分量。
    Hole,
}
