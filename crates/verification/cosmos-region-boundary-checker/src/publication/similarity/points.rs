use super::{circles::Circles, super::{
    RegionPoint, payload::Payload, separate::compare::Keys,
}};
use crate::error::{capacity_error, observe, rejected, require};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::try_sort;
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use core::cmp::Ordering;

pub(super) const NONE: u32 = u32::MAX;

pub(super) fn number(value: usize) -> Result<u32> {
    let value = u32::try_from(value).map_err(|_| capacity_error())?;
    if value == NONE { return Err(capacity_error()); }
    Ok(value)
}

/// 以原像及新锚点组成共享精确点轴。普通旧缝在原子身份中可见，永久点号为空。
pub(super) struct Points<'l, 'a> {
    data: [&'a Payload<'a>; 2],
    inverse: BudgetedScratch<'l, u32>,
    unique: BudgetedScratch<'l, [u32; 2]>,
    kept: BudgetedScratch<'l, u32>,
}

impl<'l, 'a> Points<'l, 'a> {
    /// @brief 对 g(V_source)∪A(gR) 排序并以真实二次点相等去重。
    /// @post 每点保存代表和可选的永久号。原必要顶点和新锚点坐标碰合时共享同一号。
    /// @complexity N 个点、L 位许可，O(N log(N+1) L³) 时间、O(N) 索引与 O(L) 比较位。
    pub(super) fn build(
        data: [&'a Payload<'a>; 2], circles: &Circles<'_>, keys: &mut Keys<'_, '_>,
        ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    ) -> Result<Self> {
        let count = data[0].shape.points.checked_add(data[1].shape.points).ok_or_else(capacity_error)?;
        let mut order = BudgetedScratch::try_allocate(ledger, count)?;
        for i in 0..count {
            observe(cancel)?;
            order.push(number(i)?)?;
        }
        let point = |id| {
            let (payload, index) = lookup(data, id);
            payload.point(index)
        };
        try_sort(order.as_mut_slice(), |&a, &b| keys.points(point(a)?, point(b)?))?;
        let mut unique = BudgetedScratch::try_allocate(ledger, count)?;
        let mut kept = BudgetedScratch::try_allocate(ledger, count)?;
        let mut inverse = BudgetedScratch::try_allocate_filled(ledger, count, NONE, cancel)?;

        let order = order.as_slice();
        let mut start = 0;
        while start < count {
            observe(cancel)?;
            let representative = order[start];
            let old = data[0].shape.points;
            let needed = |i: u32| Ok(i as usize >= old || circles.required(i as usize)?);
            let mut required = needed(representative)?;
            let mut end = start + 1;
            let first = point(representative)?;
            while end < count && keys.points(first, point(order[end])?)? == Ordering::Equal {
                required |= needed(order[end])?;
                end += 1;
            }
            let rank = number(unique.as_slice().len())?;
            let stable = if required {
                let id = number(kept.as_slice().len())?;
                kept.push(rank)?;
                id
            } else { NONE };
            unique.push([representative, stable])?;
            for &id in &order[start..end] {
                observe(cancel)?;
                inverse.as_mut_slice()[id as usize] = rank;
            }
            start = end;
        }
        Ok(Self { data, inverse, unique, kept })
    }

    pub(super) fn rank(&self, input: usize) -> Result<u32> {
        let rank = self.inverse.as_slice().get(input).copied().ok_or_else(rejected)?;
        require(rank != NONE)?;
        Ok(rank)
    }

    pub(super) fn stable(&self, rank: u32) -> Result<Option<u32>> {
        let &[_, id] = self.unique.as_slice().get(rank as usize).ok_or_else(rejected)?;
        Ok((id != NONE).then_some(id))
    }

    pub(super) fn record(&self, rank: u32) -> Result<&[u32]> {
        let &[raw, _] = self.unique.as_slice().get(rank as usize).ok_or_else(rejected)?;
        let (payload, index) = lookup(self.data, raw);
        payload.raw_record(index)
    }

    pub(super) fn point(&self, rank: u32) -> Result<RegionPoint<'_>> {
        let &[raw, _] = self.unique.as_slice().get(rank as usize).ok_or_else(rejected)?;
        let (payload, index) = lookup(self.data, raw);
        payload.point(index)
    }

    pub(super) fn kept(&self) -> &[u32] { self.kept.as_slice() }

    /// 逐个原点、锚点及目标点核对成员和去重。逆表只用于定位，实际点值仍独立对比。
    pub(super) fn check(
        &self, target: &Payload<'_>, circles: &Circles<'_>, keys: &mut Keys<'_, '_>, ledger: &ResourceLedger, cancel: CancellationToken<'_>,
    ) -> Result<()> {
        require(target.shape.points == self.kept().len())?;
        let mut previous = None;
        for (i, &rank) in self.kept().iter().enumerate() {
            observe(cancel)?;
            require(self.stable(rank)? == Some(number(i)?))?;
            same_words(self.record(rank)?, target.raw_record(i)?, cancel)?;
            let point = target.point(i)?;
            if let Some(last) = previous {
                require(keys.points(last, point)? == Ordering::Less)?;
            }
            previous = Some(point);
        }
        let mut needed = BudgetedScratch::try_allocate_filled(ledger, self.kept().len(), 0u8, cancel)?;
        for (raw, &rank) in self.inverse.as_slice().iter().enumerate() {
            observe(cancel)?;
            let (payload, id) = lookup(self.data, number(raw)?);
            same_words(self.record(rank)?, payload.raw_record(id)?, cancel)?;
            if raw >= self.data[0].shape.points || circles.required(raw)? {
                let stable = self.stable(rank)?.ok_or_else(rejected)? as usize;
                *needed.as_mut_slice().get_mut(stable).ok_or_else(rejected)? = 1;
            }
        }
        for &required in needed.as_slice() {
            observe(cancel)?;
            require(required != 0)?;
        }
        Ok(())
    }
}

fn lookup<'a>(data: [&'a Payload<'a>; 2], raw: u32) -> (&'a Payload<'a>, usize) {
    if (raw as usize) < data[0].shape.points { (data[0], raw as usize) }
    else { (data[1], raw as usize - data[0].shape.points) }
}

pub(super) fn same_words(a: &[u32], b: &[u32], cancel: CancellationToken<'_>) -> Result<()> {
    require(a.len() == b.len())?;
    for (a, b) in a.chunks(256).zip(b.chunks(256)) {
        observe(cancel)?;
        require(a == b)?;
    }
    Ok(())
}
