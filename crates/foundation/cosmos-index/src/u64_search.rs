use core::ops::Range;
use cosmos_foundation::{CancellationToken, Result};
use crate::SortedIndices;
use crate::u64_common::{observe, to_u64};

impl<K> SortedIndices<'_, '_, '_, K> {
    /// 完整查找首个>=key的秩，未命中返回n；空视图仍先观察取消。
    /// 精确u64比较，O(log n)时间/O(1)空间，无申请；取消不伪装成未命中。
    pub fn lower_bound(&self, key: u64, cancel: CancellationToken<'_>) -> Result<u64> {
        observe(cancel)?;
        let mut lo = 0;
        let mut hi = self.order.len();
        while lo < hi {
            observe(cancel)?;
            let mid = lo + (hi - lo) / 2;
            let read = self.key_at_rank(mid);
            let current = read?;
            if current < key { lo = mid + 1; } else { hi = mid; }
        }
        let converted = to_u64(lo);
        converted
    }

    /// 完整查找首个>key的秩，未命中返回n；空视图仍先观察取消。
    /// 精确u64比较，O(log n)时间/O(1)空间，无申请或可变共享状态。
    pub fn upper_bound(&self, key: u64, cancel: CancellationToken<'_>) -> Result<u64> {
        observe(cancel)?;
        let mut lo = 0;
        let mut hi = self.order.len();
        while lo < hi {
            observe(cancel)?;
            let mid = lo + (hi - lo) / 2;
            let read = self.key_at_rank(mid);
            let current = read?;
            if current <= key { lo = mid + 1; } else { hi = mid; }
        }
        let converted = to_u64(lo);
        converted
    }

    /// 两次完整搜索后才返回全部等键来源的半开区间，O(log n)/O(1)。
    /// 任一搜索取消均失败；正常未命中为空区间，无申请/回调。
    pub fn equal_range(&self, key: u64, cancel: CancellationToken<'_>) -> Result<Range<u64>> {
        observe(cancel)?;
        let lower_result = self.lower_bound(key, cancel);
        let lower = lower_result?;
        let upper_result = self.upper_bound(key, cancel);
        let upper = upper_result?;
        let assembled = lower..upper;
        Ok(assembled)
    }
}
