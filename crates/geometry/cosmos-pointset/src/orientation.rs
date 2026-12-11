/// 右手 P0 坐标系中有序三点的转向。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Orientation {
    /// 行列式为负，顺时针转向。
    Clockwise,
    /// 行列式为零，包括重复点。
    Collinear,
    /// 行列式为正，逆时针转向。
    Counterclockwise,
}
