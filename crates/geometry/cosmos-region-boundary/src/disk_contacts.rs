use crate::DiskContactKind;
use cosmos_foundation::{Error, ErrorCode, Result};
use core::cmp::Ordering;

pub const MAX_TWICE_RADIUS: u64 = 2 * u32::MAX as u64;

/// @brief 构造器判定两份圆盘的候选类别。
/// @pre 输入中心为已准入 P0 点，坐标和直径均以整纳米表示。
/// @return 分离或直径为零返回空。保持奇直径的半纳米半径及方向性的内含。
/// @complexity 固定宽整数运算，时间与空间均为 O(1)。
pub fn classify(input: [(i32, i32, u32); 2]) -> Option<DiskContactKind> {
    classify_bounded(input.map(|(x, y, diameter)| (x, y, u64::from(diameter))))
}

/// @brief 对已核 P0 圆心和整纳米两倍半径作同一精确分类。
/// @pre 圆心在 P0，每个两倍半径至多 `MAX_TWICE_RADIUS`。
/// @return 超出宽径合同返回 `ContractMismatch`。零半径没有面积盘。
/// @complexity O(1) 时间和空间，直径和小于 2³⁴，保持 i128 完整平方。
pub fn classify_twice_radius(input: [(i32, i32, u64); 2]) -> Result<Option<DiskContactKind>> {
    if input.iter().any(|&(_, _, diameter)| diameter > MAX_TWICE_RADIUS) {
        return Err(Error::new(ErrorCode::ContractMismatch));
    }
    Ok(classify_bounded(input))
}

fn classify_bounded([(ax, ay, ad), (bx, by, bd)]: [(i32, i32, u64); 2]) -> Option<DiskContactKind> {
    use DiskContactKind::*;
    if ad == 0 || bd == 0 { return None; }
    // P0 两轴差各至多 2×10⁹，平方和乘四至多 3.2×10¹⁹。
    let dx = i128::from(ax) - i128::from(bx);
    let dy = i128::from(ay) - i128::from(by);
    let squared = 4 * (dx * dx + dy * dy);
    let sum = i128::from(ad) + i128::from(bd);
    match squared.cmp(&(sum * sum)) {
        Ordering::Greater => return None,
        Ordering::Equal => return Some(ExternalTangent),
        Ordering::Less => {}
    }
    let diff = i128::from(ad) - i128::from(bd);
    Some(match squared.cmp(&(diff * diff)) {
        Ordering::Greater => Crossing,
        Ordering::Equal if diff == 0 => Coincident,
        Ordering::Equal if diff > 0 => FirstContainsSecondTangent,
        Ordering::Equal => SecondContainsFirstTangent,
        Ordering::Less if diff > 0 => FirstContainsSecond,
        Ordering::Less => SecondContainsFirst,
    })
}
