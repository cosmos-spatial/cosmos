use super::{distance, order::Orders, query::Query, result::decode};
use crate::error::{observe, rejected, require};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, ErrorStage, Result};
use cosmos_pointset_checker::Point;
use cosmos_region_boundary::round_segment_clearance::RoundSegment;

type Endpoint = (i64, usize, usize);
type Key = (Endpoint, Endpoint);

/// @brief 从原输入核对候选盒的实际来源和唯一性，并独立推导真实命中数。
/// @pre 有索引时，expected 已独立建立并验证同一排序及紧凑来源表。
/// @post 有索引时每来源的预期数恰好耗尽，小批时覆盖完整的原始笛卡尔积。
/// 已证明必须返回的真实命中超过预算时立即失败。
pub(super) fn real_count(query: Query<'_>, order: Option<&mut Orders<'_>>, expected: &mut [u64],
    max_hits: u64, cancel: CancellationToken<'_>) -> Result<(u64, u64)> {
    let mut boxes = 0u64;
    let mut hits = 0;
    let mut count_hit = |pair| {
        if distance::relation(pair, query.threshold).is_some() {
            if hits == max_hits {
                let mut error = Error::new(ErrorCode::BudgetExceeded);
                error.stage = Some(ErrorStage::ResourceAdmission);
                return Err(error);
            }
            hits += 1;
        }
        Ok(())
    };
    if let Some(orders) = order {
        let mut previous = None;
        orders.visit(cancel, |dense, ids| {
            let pair = query.pair(ids)?;
            require(overlaps(pair, query.threshold))?;
            let (key, late) = sweep_key(query.threshold, ids, pair);
            require(previous.is_none_or(|old| old < key))?;
            previous = Some(key);
            let remaining = expected.get_mut(dense[late]).ok_or_else(rejected)?;
            *remaining = remaining.checked_sub(1).ok_or_else(rejected)?;
            boxes += 1;
            count_hit(pair)
        })?;
        for &remaining in expected.iter() {
            observe(cancel)?;
            require(remaining == 0)?;
        }
    } else if query.direct() {
        observe(cancel)?;
        let [left, right] = query.input;
        if right.is_empty() { return Ok((0, 0)); }
        // 直接从原切片走完整个有界笛卡尔积。原段任一轴的严格间隙大于中心距上界时，
        // 已能排除净距命中。其余对用独立差集距离判定，闭轴相等仍进入窄判。
        for &a in left {
            for &b in right {
                observe(cancel)?;
                let pair = [a, b];
                if overlaps(pair, query.threshold) {
                    boxes += 1;
                    count_hit(pair)?;
                }
            }
        }
    } else {
        // 规模较大但没有建序时，独立确认至少一侧确无正径来源。
        for batch in query.input {
            let mut empty = true;
            for segment in batch {
                observe(cancel)?;
                if segment.diameter_nm != 0 { empty = false; break; }
            }
            if empty { return Ok((0, 0)); }
        }
        return Err(rejected());
    }
    Ok((boxes, hits))
}

/// @brief 核对将发布的同一冻结载荷。每行真实且唯一，数目等于独立已知命中总数。
/// @complexity K 行 O(K) 时间和 O(1) 额外空间。冻结载荷不复制。
pub(super) fn frozen(query: Query<'_>, words: &[u64], hits: u64, cancel: CancellationToken<'_>) -> Result<()> {
    observe(cancel)?;
    let words_expected = hits.checked_mul(2).ok_or_else(rejected)?;
    require(u64::try_from(words.len()).ok() == Some(words_expected))?;
    let mut previous = None;
    for row in words.chunks_exact(2) {
        observe(cancel)?;
        let hit = decode(row).ok_or_else(rejected)?;
        let [i, j] = hit.indices;
        let ids = [usize::try_from(i).map_err(|_| rejected())?, usize::try_from(j).map_err(|_| rejected())?];
        let pair = query.pair(ids)?;
        let key = if query.direct() { ((0, 0, ids[0]), (0, 1, ids[1])) }
            else { sweep_key(query.threshold, ids, pair).0 };
        require(previous.is_none_or(|old| old < key))?;
        previous = Some(key);
        require(distance::relation(pair, query.threshold) == Some(hit.kind))?;
    }
    Ok(())
}

fn sweep_key(threshold: u32, ids: [usize; 2], pair: [RoundSegment; 2]) -> (Key, usize) {
    let x = |side: usize| (low(pair[side], threshold, Point::x), side, ids[side]);
    let first = x(0);
    let second = x(1);
    let (later, early) = if first < second { (second, 0) } else { (first, 1) };
    let earlier_y = (low(pair[early], threshold, Point::y), early, ids[early]);
    ((later, earlier_y), later.1)
}

fn low(segment: RoundSegment, threshold: u32, coord: impl Fn(Point) -> i32) -> i64 {
    let [a, b] = segment.center.map(coord);
    2 * i64::from(a.min(b)) - i64::from(segment.diameter_nm) - i64::from(threshold)
}

/// 由中心段每轴投影的真实单侧间隔核对闭盒交，独立于构造的端点排序。
fn overlaps([a, b]: [RoundSegment; 2], threshold: u32) -> bool {
    if a.diameter_nm == 0 || b.diameter_nm == 0 { return false; }
    let reach = i64::from(a.diameter_nm) + i64::from(b.diameter_nm) + 2 * i64::from(threshold);
    let axis = |coord: fn(Point) -> i32| {
        let [a0, a1] = a.center.map(coord).map(i64::from);
        let [b0, b1] = b.center.map(coord).map(i64::from);
        let gap = (a0.min(a1) - b0.max(b1)).max(b0.min(b1) - a0.max(a1));
        2 * gap <= reach
    };
    axis(Point::x) && axis(Point::y)
}
