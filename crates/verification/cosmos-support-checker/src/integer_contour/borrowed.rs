use super::{IntegerContours, fragment::input_error};
use crate::error::{overflow, observe};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_intersection::try_sort;
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use core::mem::{size_of, size_of_val};

type AddressRange = [usize; 2];

/// @brief 计入调用方借用范围的并集，同时保留片段出现总数。
/// @note 地址仅用于只读范围统计。准备时的逐出现上界早退，几何阶段按实际并集记账。
/// @complexity C 为轮廓数，已按地址单调排列时 O(C) 时间、O(1) 槽，其余为排序
/// O(C log(C+1)) 时间和 C 个独占地址对。返回前归还准备账目的全部动态存储。
pub fn measure_integer_contours(
    contours: IntegerContours<'_>,
    fixed: u64,
    limit: u64,
    cancel: CancellationToken<'_>,
) -> Result<(usize, u64)> {
    let (directory, bytes) = contours.directory();
    let start = directory.addr();
    let directory = [start, start.checked_add(bytes).ok_or_else(overflow)?];
    let mut count = 0usize;
    let mut conservative = bytes as u64;
    let available = limit.checked_sub(fixed).ok_or_else(exceeded)?;
    if conservative > available {
        return Err(exceeded());
    }
    let (mut ascending, mut descending, mut previous) = (true, true, None);
    for row in contours.iter() {
        let contour = row.fragments;
        observe(cancel)?;
        if contour.is_empty() {
            return Err(input_error(ErrorCode::ContractMismatch));
        }
        count = count.checked_add(contour.len()).ok_or_else(overflow)?;
        conservative = conservative.checked_add(size_of_val(contour) as u64).ok_or_else(overflow)?;
        if conservative > available {
            return Err(exceeded());
        }
        let start = contour.as_ptr().addr();
        if let Some(previous) = previous {
            ascending &= previous <= start;
            descending &= previous >= start;
        }
        previous = Some(start);
    }

    let entries = contours.iter().map(|row| range(row.fragments));
    let borrowed = if ascending {
        union(directory, entries, cancel)?
    } else if descending {
        union(directory, entries.rev(), cancel)?
    } else {
        let prepare_fixed = fixed.checked_add(preparation_control_bytes()).ok_or_else(overflow)?;
        let ledger = ResourceLedger::new(conservative, prepare_fixed, limit, limit)?;
        let result = (|| {
            let mut spans = BudgetedScratch::try_allocate(&ledger, contours.len())?;
            for span in entries {
                observe(cancel)?;
                spans.push(span?)?;
            }
            try_sort(spans.as_mut_slice(), |a, b| {
                observe(cancel)?;
                Ok(a.cmp(b))
            })?;
            union(directory, spans.as_slice().iter().copied().map(Ok), cancel)
        })();
        ledger.seal()?;
        result?
    };
    Ok((count, borrowed))
}

fn union(
    [lo, hi]: AddressRange,
    ranges: impl Iterator<Item = Result<AddressRange>>,
    cancel: CancellationToken<'_>,
) -> Result<u64> {
    let mut bytes = (hi - lo) as u64;
    let mut end_of_cover = 0;
    for range in ranges {
        observe(cancel)?;
        let [start, end] = range?;
        let fresh = start.max(end_of_cover);
        let length = end.saturating_sub(fresh);
        let overlap = hi.min(end).saturating_sub(lo.max(fresh));
        bytes = bytes.checked_add((length - overlap) as u64).ok_or_else(overflow)?;
        end_of_cover = end_of_cover.max(end);
    }
    Ok(bytes)
}

fn range<T>(slice: &[T]) -> Result<AddressRange> {
    let start = slice.as_ptr().addr();
    let end = start.checked_add(size_of_val(slice)).ok_or_else(overflow)?;
    Ok([start, end])
}

fn exceeded() -> Error {
    Error::new(ErrorCode::BudgetExceeded)
}

pub(super) fn scan_control_bytes() -> u64 {
    size_of::<(
        [AddressRange; 4], [Result<AddressRange>; 3], [usize; 6], [u64; 6],
        [Option<usize>; 2], [bool; 2], [CancellationToken<'_>; 3],
        [IntegerContours<'_>; 4], [super::DirectedContour<'_>; 3], [core::ops::Range<usize>; 3],
        Result<(usize, u64)>,
    )>() as u64
}

fn preparation_control_bytes() -> u64 {
    size_of::<(
        ResourceLedger, BudgetedScratch<'_, AddressRange>, Result<BudgetedScratch<'_, AddressRange>>,
        [AddressRange; 2], [usize; 6], [u64; 2], [Result<()>; 2],
        [&[AddressRange]; 3], &mut [AddressRange], [Result<core::cmp::Ordering>; 2],
        [core::slice::Iter<'_, AddressRange>; 3],
    )>() as u64
}
