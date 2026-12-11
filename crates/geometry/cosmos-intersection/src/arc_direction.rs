//! 单次非整圆弧的遍历方向，不推断短弧或长弧。

/// 正向平面内的圆周方向；顺时针包含通过交换逆时针区间端点判定。
#[derive(Clone, Copy)]
pub enum ArcDirection {
    Clockwise,
    Counterclockwise,
}
