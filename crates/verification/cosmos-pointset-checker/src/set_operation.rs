/// 固定 P0 坐标系内的有限点集运算。差集保持操作数方向。
#[derive(Clone, Copy)]
pub enum PointSetOperation {
    Union,
    Intersection,
    Difference,
    SymmetricDifference,
}
