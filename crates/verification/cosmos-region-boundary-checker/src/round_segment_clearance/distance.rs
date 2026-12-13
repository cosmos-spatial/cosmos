use super::RoundSegmentClearanceKind::{self, Equal, Less};
use cosmos_region_boundary::round_segment_clearance::RoundSegment;
use core::cmp::Ordering;

type Vector = [i64; 2];

/// 按净距下限交付关系，零下限时合并接触和覆盖两种命中。
pub(crate) fn relation(pair: [RoundSegment; 2], threshold: u32) -> Option<RoundSegmentClearanceKind> {
    let order = center_order(pair, threshold)?;
    match order {
        Ordering::Greater => None,
        Ordering::Less if threshold != 0 => Some(Less),
        _ => Some(Equal),
    }
}

/// @brief 从实际原段独立核对中心距与半径和加下限的关系。
/// @pre 各坐标在 P0，阈值及直径为整纳米。
/// @note 两段差集是闭平行四边形，可能退化为闭段或单点。非退化且含原点时中心距为零。
/// 其余情形最短点在四条闭边的并集上。退化时该并集覆盖整个差集。
/// @complexity O(1) 固定宽整数运算，无分配。
pub(crate) fn center_order([left, right]: [RoundSegment; 2], threshold: u32) -> Option<Ordering> {
    if left.diameter_nm == 0 || right.diameter_nm == 0 { return None; }
    let [a, b] = left.center.map(|p| [i64::from(p.x()), i64::from(p.y())]);
    let [c, d] = right.center.map(|p| [i64::from(p.x()), i64::from(p.y())]);
    let vertices = [difference(a, c), difference(b, c), difference(b, d), difference(a, d)];
    let edges = [difference(b, a), difference(c, d), difference(a, b), difference(d, c)];
    let area = cross(edges[0], edges[1]);
    let bound = u128::from(left.diameter_nm) + u128::from(right.diameter_nm) + 2 * u128::from(threshold);
    let bound_squared = bound * bound;
    // 每项 orient(edge, -vertex) 对非退化凸差集给出同一侧的半平面条件。
    let contains_origin = area != 0 && (0..4).all(|i| {
        let value = cross(edges[i], vertices[i]);
        if area > 0 { value <= 0 } else { value >= 0 }
    });
    let order = if contains_origin { Ordering::Less } else {
        (0..4).map(|i| compare_edge(vertices[i], vertices[(i + 1) % 4], edges[i], bound_squared))
            .min().unwrap_or(Ordering::Greater)
    };
    Some(order)
}

fn compare_edge(start: Vector, end: Vector, axis: Vector, bound_squared: u128) -> Ordering {
    let projected = -dot(start, axis);
    if projected <= 0 { return (4 * dot(start, start) as u128).cmp(&bound_squared); }
    let length_squared = dot(axis, axis);
    if projected >= length_squared { return (4 * dot(end, end) as u128).cmp(&bound_squared); }
    // 轴向量和差集顶点每个分量至多 2×10⁹，故 4 det² ≤ 4(8×10¹⁸)²，
    // 小于 2¹²⁸。阈值乘边长平方若溢出，则只可能大于该精确左项。
    let determinant = cross(start, axis).unsigned_abs();
    match bound_squared.checked_mul(length_squared as u128) {
        Some(scaled_bound) => (4 * determinant * determinant).cmp(&scaled_bound),
        None => Ordering::Less,
    }
}

fn difference([ax, ay]: Vector, [bx, by]: Vector) -> Vector { [ax - bx, ay - by] }

fn cross([ax, ay]: Vector, [bx, by]: Vector) -> i128 {
    i128::from(ax) * i128::from(by) - i128::from(ay) * i128::from(bx)
}

fn dot([ax, ay]: Vector, [bx, by]: Vector) -> i128 {
    i128::from(ax) * i128::from(bx) + i128::from(ay) * i128::from(by)
}
