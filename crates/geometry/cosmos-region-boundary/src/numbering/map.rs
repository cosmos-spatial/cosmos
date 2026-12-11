use crate::storage::{index, invariant_error, observe, slot};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::try_sort;
use core::cmp::Ordering;

/// 封存的一层双向置换。两个等长索引的值都在同一层的编号域内。
pub(super) struct NumberingMap<'o> {
    stable_to_source: &'o [u64],
    source_to_stable: &'o [u64],
}

impl<'o> NumberingMap<'o> {
    /// @brief 原地排序完整源号置换，再线性回填逆映射。
    /// @pre `slots` 精确包含两倍于当前层元素数的槽。比较器使用已确定的互异几何键。
    /// @complexity N 为本层元素数，排序至多 O(N log(N+1)) 次比较和交换，
    /// 初始化与求逆用时 O(N)，额外空间 O(1)。
    pub(super) fn sort(
        slots: &'o mut [u64],
        mut compare: impl FnMut(usize, usize) -> Result<Ordering>,
        cancel: CancellationToken<'_>,
    ) -> Result<Self> {
        let (stable_to_source, source_to_stable) = slots.split_at_mut(slots.len() / 2);
        for (source, entry) in stable_to_source.iter_mut().enumerate() {
            observe(cancel)?;
            *entry = slot(source)?;
        }
        try_sort(stable_to_source, |&left, &right| {
            observe(cancel)?;
            compare(index(left)?, index(right)?)
        })?;
        for (stable, &source) in stable_to_source.iter().enumerate() {
            observe(cancel)?;
            *source_to_stable.get_mut(index(source)?).ok_or_else(invariant_error)? = slot(stable)?;
        }
        Ok(Self { stable_to_source, source_to_stable })
    }

    pub(super) fn count(&self) -> usize {
        self.stable_to_source.len()
    }

    pub(super) fn source(&self, stable: usize) -> Option<usize> {
        index(*self.stable_to_source.get(stable)?).ok()
    }

    pub(super) fn stable(&self, source: usize) -> Option<usize> {
        index(*self.source_to_stable.get(source)?).ok()
    }
}
