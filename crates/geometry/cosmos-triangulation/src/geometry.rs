use cosmos_pointset_checker::Point;

pub fn point_key(point: Point) -> (i32, i32) { (point.x(), point.y()) }

/// @brief 精确有符号的双倍面积。P0 两轴闭区间 ±10⁹ nm。
pub fn orientation(a: Point, b: Point, c: Point) -> i128 {
    let [a, b, c] = [a, b, c].map(axis);
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

/// @brief 四行按传入顺序排列的精确入圆行列式。ABC 逆时针时正值表示 D 严格入圆。
/// @note 沿平方和列展开。每项绝对值至多 2·10¹⁸ × 8·10¹⁸，四项的部分和在 i128 内。
/// 前三点共线仍计算行列式，分治归并的有序测试可能消费非零结果。
pub fn incircle(a: Point, b: Point, c: Point, d: Point) -> i128 {
    norm(a) * orientation(b, c, d) - norm(b) * orientation(a, c, d)
        + norm(c) * orientation(a, b, d) - norm(d) * orientation(a, b, c)
}

fn axis(p: Point) -> [i128; 2] { [i128::from(p.x()), i128::from(p.y())] }

fn norm(p: Point) -> i128 {
    let [x, y] = axis(p);
    x * x + y * y
}
