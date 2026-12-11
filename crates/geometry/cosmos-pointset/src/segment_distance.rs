use core::cmp::Ordering;

use crate::{
    Orientation, Point, orientation,
    predicates::{cross, displacement, dot, squared_distance},
};

/// 比较合法 P0 点到闭线段最短距离的平方与 `threshold`，阈值单位为 nm²。
/// 包含两端，零长度线段等价于单点。内部垂足的平方距离可为非整数，比较仍精确。
/// 时间和辅助空间均为 O(1)，无动态分配或近似。
pub fn compare_point_segment_squared_distance(
    point: Point,
    [a, b]: [Point; 2],
    threshold: u64,
) -> Ordering {
    compare_point_segment_scaled::<1>(point, [a, b], u128::from(threshold))
}

fn compare_point_segment_scaled<const SCALE: u128>(point: Point, [a, b]: [Point; 2], threshold: u128) -> Ordering {
    let axis = displacement(a, b);
    let offset = displacement(a, point);
    let projection = dot(axis, offset);
    if projection <= 0 {
        return (SCALE * squared_distance(a, point) as u128).cmp(&threshold);
    }
    let length_squared = dot(axis, axis);
    if projection >= length_squared {
        return (SCALE * squared_distance(b, point) as u128).cmp(&threshold);
    }
    // 垂足参数严格在 (0, 1)。交叉相乘前先拓宽，比较两侧均小于 u128::MAX。
    // 无缩放时右侧至多 (2⁶⁴−1)×8×10¹⁸。四倍入口已限制阈值，
    // 此时两侧均不超过 4×(8×10¹⁸)²。
    let area = u128::from(cross(axis, offset).unsigned_abs());
    let scaled_threshold = threshold * (length_squared as u128);
    (SCALE * area * area).cmp(&scaled_threshold)
}

/// 比较两条合法 P0 闭线段之间最短距离的平方与 `threshold`，阈值单位为 nm²。
/// 相交距离为零，允许端点接触、共线重叠和零长度线段。
/// 时间和辅助空间均为 O(1)，无动态分配或近似。
pub fn compare_segment_segment_squared_distance(
    first: [Point; 2],
    second: [Point; 2],
    threshold: u64,
) -> Ordering {
    compare_segments_scaled::<1>(first, second, u128::from(threshold))
}

/// @brief 比较两条合法 P0 闭段的四倍最短平方距离与整型阈值，单位为 nm²。
/// @pre 端点在同一 P0 坐标系。允许零长、共线及相交线段。
/// @complexity O(1) 时间和额外空间，无分配、求根或舍入。
pub fn compare_segment_segment_quadrupled_squared_distance(
    first: [Point; 2], second: [Point; 2], threshold: u128,
) -> Ordering {
    // 任取两个端点就给出中心段最短距离的上界，两轴差各至多 2×10⁹ nm。
    const MAX: u128 = 32_000_000_000_000_000_000;
    if threshold > MAX { return Ordering::Less; }
    if threshold % 4 == 0 {
        compare_segments_scaled::<1>(first, second, threshold / 4)
    } else {
        compare_segments_scaled::<4>(first, second, threshold)
    }
}

fn compare_segments_scaled<const SCALE: u128>(first: [Point; 2], second: [Point; 2], threshold: u128) -> Ordering {
    let [a, b] = first;
    let [c, d] = second;
    if opposite(orientation(a, b, c), orientation(a, b, d))
        && opposite(orientation(c, d, a), orientation(c, d, b))
    {
        return 0.cmp(&threshold);
    }
    // 非真穿越时，最短距离可在至少有一侧落在端点的点对上取得。
    // 若两个严格内点同时实现最短距离，其连线垂直于双方，两线段平行，
    // 可沿共同方向平移点对直至一侧抵达端点，距离保持。
    compare_point_segment_scaled::<SCALE>(a, second, threshold)
        .min(compare_point_segment_scaled::<SCALE>(b, second, threshold))
        .min(compare_point_segment_scaled::<SCALE>(c, first, threshold))
        .min(compare_point_segment_scaled::<SCALE>(d, first, threshold))
}

fn opposite(a: Orientation, b: Orientation) -> bool {
    matches!((a, b),
        (Orientation::Clockwise, Orientation::Counterclockwise)
        | (Orientation::Counterclockwise, Orientation::Clockwise))
}
