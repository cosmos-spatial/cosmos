use super::{Disk, endpoint};
use crate::error::{capacity_error, observe};
use cosmos_foundation::{CancellationToken, Result};

pub(super) const BUCKETS: usize = 256;
pub(super) const MIN_ENDPOINTS: usize = 512;

/// @brief 对一个轴的闭端按坐标、低高类别及原稠密源号排序。
/// @pre order、keys、alternate 长度均为 E=2·source.len()，histogram 长度为 256。
/// P0 圆心的双倍坐标加减 u32 直径在 (−2³³, 2³³) 内。
/// @post 偏置及最低类别位产生不超过 35 位的键。五轮稳定分配补足等键源序，
/// 最终序在 order 中，另一轴从独立源序重建。后续扫掠清空被借用的活动树。
/// @complexity O(E) 时间，复用现有两个 E 槽及 256 槽直方图，不分配。
pub(super) fn sort(
    input: &[Disk], source: &[usize], axis: usize, order: &mut [usize], keys: &mut [usize],
    alternate: &mut [usize], histogram: &mut [usize], cancel: CancellationToken<'_>,
) -> Result<()> {
    let bias = 1i64 << 33;
    for (dense, &source) in source.iter().enumerate() {
        if dense % BUCKETS == 0 { observe(cancel)?; }
        for side in 0..2 {
            let end = 2 * dense + side;
            let coordinate = endpoint(input[source], axis, side, dense).0;
            let key = ((coordinate + bias) << 1) | side as i64;
            keys[end] = usize::try_from(key).map_err(|_| capacity_error())?;
            alternate[end] = end;
        }
    }
    // 从备用区开始。奇数轮完成时正式轴拥有最后一份全序。
    for digit in 0..5 {
        let (from, to) = if digit % 2 == 0 { (&*alternate, &mut *order) } else { (&*order, &mut *alternate) };
        pass(from, to, keys, histogram, digit * 8, cancel)?;
    }
    Ok(())
}

fn pass(
    from: &[usize], to: &mut [usize], keys: &[usize], histogram: &mut [usize], shift: usize,
    cancel: CancellationToken<'_>,
) -> Result<()> {
    histogram.fill(0);
    for chunk in from.chunks(BUCKETS) {
        observe(cancel)?;
        for &end in chunk {
            histogram[(keys[end] >> shift) & (BUCKETS - 1)] += 1;
        }
    }
    let mut offset = 0;
    for count in histogram.iter_mut() {
        let start = offset;
        offset += *count;
        *count = start;
    }
    // 逐桶按原扫描顺序递增写入。频数前缀覆盖全长，桶区间两两互斥。
    for chunk in from.chunks(BUCKETS) {
        observe(cancel)?;
        for &end in chunk {
            let next = &mut histogram[(keys[end] >> shift) & (BUCKETS - 1)];
            to[*next] = end;
            *next += 1;
        }
    }
    Ok(())
}
