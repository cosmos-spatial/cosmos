use cosmos_pointset::{Point, compare_segment_segment_quadrupled_squared_distance};
use core::cmp::Ordering;

/// 同一 P0 平面内的闭中心段和整纳米直径。奇直径保留精确半纳米半径。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RoundSegment {
    pub center: [Point; 2],
    pub diameter_nm: u32,
}

/// @brief 精确比较两条圆端直段的铜形净距与整纳米阈值。
/// @pre 两条中心线端点都属于同一 P0 坐标系。两个直径与阈值均为整纳米。
/// @return 任一直径为零时返回 `None`，表示至少一侧二维材料为空。其余返回净距与阈值的次序。
/// 正直径的零长段表示闭盘。交叠和相切的净距均为零。
/// @complexity 固定宽整数运算，O(1) 时间和额外空间，无分配或输入保留。
pub fn compare_round_segment_clearance(
    first: [Point; 2], first_diameter_nm: u32,
    second: [Point; 2], second_diameter_nm: u32,
    threshold_nm: u32,
) -> Option<Ordering> {
    let order = compare_center_bound(first, first_diameter_nm, second, second_diameter_nm, threshold_nm)?;
    Some(if threshold_nm == 0 { order.max(Ordering::Equal) } else { order })
}

/// @brief 比较中心段最小距离与两个半径之和加阈值。保留零阈值下严格小于的证据。
/// @pre 同一 P0 平面，零长中心段允许。任一空直径返回 None。
/// @post 不截断为材料净距。O(1) 固定宽运算，无工作区或借用保留。
pub fn compare_center_bound(
    first: [Point; 2], first_diameter_nm: u32,
    second: [Point; 2], second_diameter_nm: u32,
    threshold_nm: u32,
) -> Option<Ordering> {
    if first_diameter_nm == 0 || second_diameter_nm == 0 { return None; }
    // 两侧直径加两倍阈值小于 2³⁴，在 u128 中精确平方。
    let diameter_sum = u128::from(first_diameter_nm) + u128::from(second_diameter_nm);
    let bound = diameter_sum + 2 * u128::from(threshold_nm);
    Some(compare_segment_segment_quadrupled_squared_distance(first, second, bound * bound))
}
