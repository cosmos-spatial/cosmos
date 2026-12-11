use super::{Disk, order::Orders, result::decode};
use crate::error::{observe, rejected, require};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, ErrorStage, Result};
use cosmos_region_boundary::DiskContactKind;

/// @brief 验证共享枚举器报告的实际闭盒对，独立推导真命中数。
/// @pre `remaining` 是对每个较晚 X 低端来源的独立应有盒对数。
/// @post 每项真实、严格有序且各来源的预期用完，因此覆盖全部闭盒对。
/// 大小上限只计算已经证明必须交付的真实命中。达到已证无法准入的下一对时即停止。
pub(super) fn real_count(input: &[Disk], orders: &mut Orders<'_>, remaining: &mut [u64],
    max_hits: u64, cancel: CancellationToken<'_>) -> Result<(usize, u64)> {
    let mut order = None;
    let mut hits = 0;
    let boxes = orders.visit(cancel, |dense, original| {
        let pair = consume_box(input, dense, original, remaining, &mut order)?;
        if relation(pair).is_some() {
            if hits == max_hits {
                let mut error = Error::new(ErrorCode::BudgetExceeded);
                error.stage = Some(ErrorStage::ResourceAdmission);
                return Err(error);
            }
            hits += 1;
        }
        Ok(())
    })?;
    for &left in remaining.iter() {
        observe(cancel)?;
        require(left == 0)?;
    }
    Ok((boxes, hits))
}

/// @brief 从实际冻结载荷读回原位置和关系，核对真值、去重及完整性。
/// 已独立确认全体真对的数目。冻结载荷中的真对互异且数目相同，故两集合相等。
/// @complexity K 行时间 O(K)，附加空间 O(1)，不解封或复制载荷。
pub(super) fn frozen(input: &[Disk], words: &[u64], hits: u64, cancel: CancellationToken<'_>) -> Result<()> {
    observe(cancel)?;
    let expected_words = hits.checked_mul(2).ok_or_else(rejected)?;
    require(u64::try_from(words.len()).ok() == Some(expected_words))?;
    let mut previous = None;
    for row in words.chunks_exact(2) {
        observe(cancel)?;
        let hit = decode(row).ok_or_else(rejected)?;
        let index = |id| usize::try_from(id).map_err(|_| rejected());
        let original = [index(hit.indices[0])?, index(hit.indices[1])?];
        let (_, pair) = verify_pair(input, original, &mut previous)?;
        require(relation(pair) == Some(hit.kind))?;
    }
    Ok(())
}

type OrderKey = ((i64, usize), (i64, usize));

/// 真实且有序的闭盒对才可消耗一个独立计数。所有计数耗尽即证明完整覆盖。
pub(crate) fn consume_box(
    input: &[Disk], dense: [usize; 2], original: [usize; 2], remaining: &mut [u64],
    order: &mut Option<OrderKey>,
) -> Result<[Disk; 2]> {
    let (late, pair) = verify_pair(input, original, order)?;
    let later = if late == original[0] { dense[0] } else { dense[1] };
    let left = remaining.get_mut(later).ok_or_else(rejected)?;
    *left = left.checked_sub(1).ok_or_else(rejected)?;
    let sum = u64::from(pair[0].diameter_nm) + u64::from(pair[1].diameter_nm);
    let [a, b] = pair.map(|disk| disk.center);
    require(2 * u64::from(a.x().abs_diff(b.x())) <= sum && 2 * u64::from(a.y().abs_diff(b.y())) <= sum)?;
    Ok(pair)
}

fn verify_pair(input: &[Disk], [a, b]: [usize; 2], previous: &mut Option<OrderKey>) -> Result<(usize, [Disk; 2])> {
    require(a < b)?;
    let first = *input.get(a).ok_or_else(rejected)?;
    let second = *input.get(b).ok_or_else(rejected)?;
    require(first.diameter_nm != 0 && second.diameter_nm != 0)?;
    let low = |center, disk: Disk, index| (2 * i64::from(center) - i64::from(disk.diameter_nm), index);
    let ax = low(first.center.x(), first, a);
    let bx = low(second.center.x(), second, b);
    let key = if ax < bx { (bx, low(first.center.y(), first, a)) }
        else { (ax, low(second.center.y(), second, b)) };
    // 一个无序对只对应这一组实际低端键。严格递增禁止重复，也覆盖同值端点。
    require(previous.is_none_or(|old| old < key))?;
    *previous = Some(key);
    let ((_, later), _) = key;
    Ok((later, [first, second]))
}

/// 从原中心计算双倍轴差，再用无符号半径和、差比较。与构造器的有符号分支独立。
pub(crate) fn relation([first, second]: [Disk; 2]) -> Option<DiskContactKind> {
    use DiskContactKind::*;
    let dx = u128::from(first.center.x().abs_diff(second.center.x())) * 2;
    let dy = u128::from(first.center.y().abs_diff(second.center.y())) * 2;
    let separation = dx * dx + dy * dy;
    let outer = u128::from(first.diameter_nm) + u128::from(second.diameter_nm);
    let inner = u128::from(first.diameter_nm.abs_diff(second.diameter_nm));
    if separation > outer * outer { return None; }
    if separation < inner * inner {
        return Some(if first.diameter_nm > second.diameter_nm { FirstContainsSecond } else { SecondContainsFirst });
    }
    if separation == inner * inner {
        return Some(if inner == 0 { Coincident } else if first.diameter_nm > second.diameter_nm {
            FirstContainsSecondTangent
        } else { SecondContainsFirstTangent });
    }
    Some(if separation == outer * outer { ExternalTangent } else { Crossing })
}
