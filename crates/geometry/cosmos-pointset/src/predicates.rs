//! P0 基础谓词使用每轴闭区间 ±10⁹ nm 内的精确整纳米坐标。
//! 这些纯值运算耗时和辅助空间均为 O(1)，无动态分配。

use core::cmp::Ordering;

use crate::{Orientation, Point};

/// 按 x、y 的顺序比较两个合法 P0 点。两个坐标均相同才返回 `Equal`。
/// 时间和辅助空间均为 O(1)，无动态分配。
pub fn compare_xy(a: Point, b: Point) -> Ordering {
    (a.x(), a.y()).cmp(&(b.x(), b.y()))
}

/// 精确判断合法 P0 点 `a`、`b`、`c` 的转向。重复或共线均返回 `Collinear`。
/// 时间和辅助空间均为 O(1)，无动态分配。
pub fn orientation(a: Point, b: Point, c: Point) -> Orientation {
    match cross(displacement(a, b), displacement(a, c)).cmp(&0) {
        Ordering::Less => Orientation::Clockwise,
        Ordering::Equal => Orientation::Collinear,
        Ordering::Greater => Orientation::Counterclockwise,
    }
}

/// 判断合法 P0 点 `p` 是否属于端点为 `a`、`b` 的闭线段。
/// 包含两端。若 `a == b`，仅当 `p == a` 时为真。
/// 时间和辅助空间均为 O(1)，无动态分配。
pub fn on_closed_segment(p: Point, a: Point, b: Point) -> bool {
    // 共线且每轴都落在相应闭区间，等价于仿射参数属于 [0, 1]。
    (a.x().min(b.x())..=a.x().max(b.x())).contains(&p.x())
        && (a.y().min(b.y())..=a.y().max(b.y())).contains(&p.y())
        && orientation(a, b, p) == Orientation::Collinear
}

/// 比较两对合法 P0 点 `a,b` 和 `c,d` 的精确平方距离，单位为 nm²。
/// 重合点之间的距离为零，两对距离相同则返回 `Equal`。
/// 时间和辅助空间均为 O(1)，无动态分配。
pub fn compare_squared_distance(a: Point, b: Point, c: Point, d: Point) -> Ordering {
    squared_distance(a, b).cmp(&squared_distance(c, d))
}

pub(super) fn displacement(a: Point, b: Point) -> (i64, i64) {
    (
        i64::from(b.x()) - i64::from(a.x()),
        i64::from(b.y()) - i64::from(a.y()),
    )
}

// P0 位移的每个差值至多 2×10⁹，两个乘积之和或差的绝对值至多 8×10¹⁸。
pub(super) fn cross((ax, ay): (i64, i64), (bx, by): (i64, i64)) -> i64 {
    ax * by - ay * bx
}

pub(super) fn dot((ax, ay): (i64, i64), (bx, by): (i64, i64)) -> i64 {
    ax * bx + ay * by
}

pub(super) fn squared_distance(a: Point, b: Point) -> i64 {
    let offset = displacement(a, b);
    dot(offset, offset)
}
