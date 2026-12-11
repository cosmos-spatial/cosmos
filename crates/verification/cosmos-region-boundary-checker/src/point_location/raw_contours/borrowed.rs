use crate::error::{capacity_error, observe};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_intersection::try_sort;
use cosmos_memory::typed_scratch_allocation_bytes;
use cosmos_pointset_checker::Point;
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use core::mem::{size_of, size_of_val};

type Span = [usize; 2];
const INLINE: usize = 8;

pub(super) fn control_bytes() -> u64 {
    size_of::<(
        [ResourceLedger; 3], [BudgetedScratch<'_, Span>; 3], [Span; 2 * INLINE + 16],
        [usize; 32], [u64; 12], [CancellationToken<'_>; 8], [Result<Span>; 6],
        [Result<(u64, u64)>; 3], [core::slice::Iter<'_, Span>; 4],
    )>() as u64
}

/// @brief 统计目录、轮廓、查询和已绑定取消状态的实际借用，并记住准备峰值。
/// @note 点存储的地址只用于区间计量。每个轮廓出现仍独立参与几何。
/// 大型乱序目录先证明完整借用上界与地址表能同在硬预算内，再申请地址表。
/// 上界不足以放行时只用固定槽按起点分批计算真实并集。动态表释放后封闭准备账。
/// @complexity C 条轮廓。小批和单调目录只用固定槽，单调目录耗时 O(C)。
/// 动态地址表用 O(C) 定容槽，排序 O(C log(C+1))。固定槽后备设 D 为不同起点数，
/// 每批最多八个起点，时间 O(C(1+ceil(D/8)))。重复起点合并为同一点位的最长借用。
pub(super) fn measure(
    contours: &[&[Point]], queries: &[Point], fixed: u64, limit: u64, cancel: CancellationToken<'_>,
) -> Result<(u64, u64)> {
    observe(cancel)?;
    let mut extra = [span(contours)?, span(queries)?];
    extra.sort_unstable();
    let token = cancel.borrowed_state_bytes() as u64;
    let points = contours.iter().map(|vertices| span(vertices));
    if contours.len() <= INLINE {
        let mut inline = [[0, 0]; INLINE];
        let ranges = &mut inline[..contours.len()];
        for (slot, range) in ranges.iter_mut().zip(points) {
            observe(cancel)?;
            *slot = range?;
        }
        sort(ranges, cancel)?;
        return total(merge(ranges.iter().copied().map(Ok), extra, cancel)?, token, fixed, limit);
    }
    let (ascending, descending) = order(contours, cancel)?;
    if ascending {
        return total(merge(points, extra, cancel)?, token, fixed, limit);
    }
    if descending {
        return total(merge(points.rev(), extra, cancel)?, token, fixed, limit);
    }

    let roots = (size_of_val(contours) as u64)
        .saturating_add(size_of_val(queries) as u64)
        .saturating_add(token);
    let Some(ledger) = address_table_ledger(contours, roots, fixed, limit, cancel)? else {
        let bytes = merge(batches(contours, cancel), extra, cancel)?;
        return total(bytes, token, fixed, limit);
    };
    let outcome = (|| {
        observe(cancel)?;
        let mut ranges = BudgetedScratch::try_allocate(&ledger, contours.len())?;
        for range in points {
            observe(cancel)?;
            ranges.push(range?)?;
        }
        sort(ranges.as_mut_slice(), cancel)?;
        let bytes = merge(ranges.as_slice().iter().copied().map(Ok), extra, cancel)?;
        // 准备账已按上界预留。报告用实际并集加仍存活的固定控制和地址表。
        total(bytes, token, ledger.snapshot().used, limit)
    })();
    ledger.seal()?;
    outcome
}

/// 地址表的申请只接收同一账目。锁定空间前已覆盖不去重的全部原借用。
fn address_table_ledger(
    contours: &[&[Point]], mut upper: u64, fixed: u64, limit: u64, cancel: CancellationToken<'_>,
) -> Result<Option<ResourceLedger>> {
    let Ok(table) = typed_scratch_allocation_bytes::<Span>(contours.len()) else { return Ok(None); };
    let Some(available) = limit.checked_sub(fixed).and_then(|free| free.checked_sub(table)) else {
        return Ok(None);
    };
    if upper > available { return Ok(None); }
    for &vertices in contours {
        observe(cancel)?;
        upper = upper.saturating_add(size_of_val(vertices) as u64);
        if upper > available { return Ok(None); }
    }
    ResourceLedger::new(upper, fixed, limit, limit).map(Some)
}

/// 按起点升序给出各自最长的区间。每轮从原目录找还未处理的最小八个起点，
/// 只保存地址，跨批次的覆盖尾端由消费方继续持有。
fn batches<'a>(
    contours: &'a [&'a [Point]], cancel: CancellationToken<'a>,
) -> impl Iterator<Item = Result<Span>> {
    let mut batch = [[0, 0]; INLINE];
    let mut after = None;
    let (mut next, mut used) = (0, 0);
    core::iter::from_fn(move || {
        if next == used {
            used = match smallest_starts(contours, &mut batch, after, cancel) {
                Ok(0) => return None,
                Ok(count) => count,
                Err(error) => return Some(Err(error)),
            };
            after = Some(batch[used - 1][0]);
            next = 0;
        }
        let current = batch[next];
        next += 1;
        Some(Ok(current))
    })
}

fn smallest_starts(
    contours: &[&[Point]], batch: &mut [Span; INLINE], after: Option<usize>, cancel: CancellationToken<'_>,
) -> Result<usize> {
    let mut used = 0;
    for &vertices in contours {
        observe(cancel)?;
        let range @ [lo, hi] = span(vertices)?;
        if after.is_some_and(|last| lo <= last) { continue; }
        let i = batch[..used].partition_point(|value| value[0] < lo);
        if i == INLINE { continue; }
        if i < used && batch[i][0] == lo {
            batch[i][1] = batch[i][1].max(hi);
        } else {
            used = (used + 1).min(INLINE);
            batch.copy_within(i..used - 1, i + 1);
            batch[i] = range;
        }
    }
    Ok(used)
}

fn span<T>(slice: &[T]) -> Result<Span> {
    let lo = slice.as_ptr().addr();
    let hi = lo.checked_add(size_of_val(slice)).ok_or_else(capacity_error)?;
    Ok([lo, hi])
}

fn order(contours: &[&[Point]], cancel: CancellationToken<'_>) -> Result<(bool, bool)> {
    let (mut ascending, mut descending) = (true, true);
    for pair in contours.windows(2) {
        observe(cancel)?;
        let [a, b] = [pair[0].as_ptr().addr(), pair[1].as_ptr().addr()];
        ascending &= a <= b;
        descending &= a >= b;
        if !(ascending || descending) { break; }
    }
    Ok((ascending, descending))
}

fn sort(ranges: &mut [Span], cancel: CancellationToken<'_>) -> Result<()> {
    try_sort(ranges, |a, b| { observe(cancel)?; Ok(a.cmp(b)) })
}

fn merge(
    spans: impl Iterator<Item = Result<Span>>, extra: [Span; 2], cancel: CancellationToken<'_>,
) -> Result<u64> {
    let mut pending = &extra[..];
    let mut covered = 0usize;
    let mut total = 0usize;
    let mut add = |[lo, hi]: Span| -> Result<()> {
        total = total.checked_add(hi.saturating_sub(lo.max(covered))).ok_or_else(capacity_error)?;
        covered = covered.max(hi);
        Ok(())
    };
    for range in spans {
        observe(cancel)?;
        let range = range?;
        while let Some((&next, rest)) = pending.split_first() {
            if next[0] > range[0] { break; }
            add(next)?;
            pending = rest;
        }
        add(range)?;
    }
    for &range in pending { add(range)?; }
    u64::try_from(total).map_err(|_| capacity_error())
}

fn total(storage: u64, token: u64, used: u64, limit: u64) -> Result<(u64, u64)> {
    let borrowed = storage.checked_add(token).ok_or_else(capacity_error)?;
    let peak = borrowed.checked_add(used).ok_or_else(capacity_error)?;
    if peak > limit { return Err(Error::new(ErrorCode::BudgetExceeded)); }
    Ok((borrowed, peak))
}
