//! 上下文内发布对象的物理共享申请账目。目录索引稳定至最后一个持有者退出。
use crate::{
    context::{MAX_OBJECTS, bounded},
    status::{ALLOCATION, INTERNAL, Result},
};
use std::mem::size_of;

pub(crate) type Range = [usize; 2];
pub(crate) const RANGES: usize = 8;
const ENTRY_COUNT: usize = MAX_OBJECTS * RANGES;
const BUCKET_COUNT: usize = 2 * ENTRY_COUNT;
const NONE: u16 = u16::MAX;
const _: () = assert!(ENTRY_COUNT < NONE as usize && BUCKET_COUNT.is_power_of_two());

pub(crate) struct CoveredAllocations([u64; ENTRY_COUNT.div_ceil(64)]);

impl CoveredAllocations {
    pub(crate) const fn new() -> Self { Self([0; ENTRY_COUNT.div_ceil(64)]) }
}

#[derive(Clone, Copy)]
pub(crate) struct Ownership {
    indices: [u16; RANGES],
}

impl Default for Ownership {
    fn default() -> Self {
        Self { indices: [NONE; RANGES] }
    }
}

#[derive(Clone, Copy)]
struct Entry {
    range: Range,
    owners: u16,
    next: u16,
}

pub(crate) struct Allocations {
    entries: Vec<Entry>,
    buckets: Vec<u16>,
    free: u16,
}

/// 一次发布需要的存储及同一上下文中的已存在区间。
pub(crate) struct Registration {
    ranges: [Range; RANGES],
    existing: Ownership,
    pub(crate) new_bytes: u64,
}

impl Allocations {
    /// 只访问仍被借用的物理登记项。同一项在本次累计中只贡献一次。
    pub(crate) fn cover(&self, ownership: Ownership, seen: &mut CoveredAllocations) -> Result<u64> {
        let mut bytes = 0;
        for id in ownership.indices.into_iter().filter(|&id| id != NONE) {
            let index = usize::from(id);
            let entry = self.entries.get(index).filter(|entry| entry.owners != 0).ok_or(INTERNAL)?;
            let mask = 1 << (index % 64);
            let word = &mut seen.0[index / 64];
            if *word & mask == 0 {
                bytes = bounded(bytes, range_size(entry.range)?)?;
                *word |= mask;
            }
        }
        Ok(bytes)
    }

    pub(crate) fn new(base: u64) -> Result<Self> {
        bounded(base, (ENTRY_COUNT * size_of::<Entry>() + BUCKET_COUNT * size_of::<u16>()) as u64)?;
        let mut entries = Vec::new();
        entries.try_reserve_exact(ENTRY_COUNT).map_err(|_| ALLOCATION)?;
        let base = bounded(base, (entries.capacity() * size_of::<Entry>()) as u64)?;
        bounded(base, (BUCKET_COUNT * size_of::<u16>()) as u64)?;
        let mut buckets = Vec::new();
        buckets.try_reserve_exact(BUCKET_COUNT).map_err(|_| ALLOCATION)?;
        bounded(base, (buckets.capacity() * size_of::<u16>()) as u64)?;
        for index in 0..ENTRY_COUNT {
            let next = if index + 1 == ENTRY_COUNT { NONE } else { (index + 1) as u16 };
            entries.push(Entry { range: [0; 2], owners: 0, next });
        }
        buckets.resize(BUCKET_COUNT, NONE);
        Ok(Self { entries, buckets, free: 0 })
    }

    pub(crate) fn allocation_bytes(&self) -> u64 {
        (self.entries.capacity() * size_of::<Entry>() + self.buckets.capacity() * size_of::<u16>()) as u64
    }

    /// 已存在的物理块必须完整相同。输入来自仍存活的 SharedBuffer，独立分配互不重叠。
    /// 每个对象至多八块，已有一个空对象槽就保有足够目录项，无需发布时申请内存。
    pub(crate) fn plan(&self, mut ranges: [Range; RANGES]) -> Result<Registration> {
        let mut existing = Ownership::default();
        let mut new_bytes = 0u64;
        let mut next_free = self.free;
        for index in 0..RANGES {
            let range = ranges[index];
            if range[0] == range[1] || ranges[..index].contains(&range) {
                ranges[index] = [0; 2];
                continue;
            }
            let bytes = range_size(range)?;
            let found = self.find(range);
            existing.indices[index] = found;
            if found == NONE {
                let entry = self.entries.get(usize::from(next_free)).ok_or(INTERNAL)?;
                next_free = entry.next;
                new_bytes = new_bytes.checked_add(bytes).ok_or(INTERNAL)?;
            }
        }
        Ok(Registration { ranges, existing, new_bytes })
    }

    /// 预检与提交之间上下文持续独占。挂载与计数修改不申请内存。
    pub(crate) fn retain(&mut self, mut plan: Registration) -> Ownership {
        for (slot, range) in plan.existing.indices.iter_mut().zip(plan.ranges) {
            if range[0] == range[1] {
                continue;
            }
            if *slot != NONE {
                self.entries[usize::from(*slot)].owners += 1;
                continue;
            }
            let bucket = bucket(range);
            *slot = self.free;
            let entry = &mut self.entries[usize::from(*slot)];
            self.free = entry.next;
            *entry = Entry { range, owners: 1, next: self.buckets[bucket] };
            self.buckets[bucket] = *slot;
        }
        plan.existing
    }

    /// 所有者的 Rust 析构结束后才退账。其余持有者继续保留同一块的完整计量。
    pub(crate) fn release(&mut self, ownership: Ownership) -> u64 {
        let mut freed = 0;
        for index in ownership.indices.into_iter().filter(|&id| id != NONE) {
            let entry = &mut self.entries[usize::from(index)];
            entry.owners -= 1;
            if entry.owners != 0 {
                continue;
            }
            let Entry { range, next, .. } = *entry;
            let bucket = bucket(range);
            let mut current = self.buckets[bucket];
            if current == index {
                self.buckets[bucket] = next;
            } else {
                while self.entries[usize::from(current)].next != index {
                    current = self.entries[usize::from(current)].next;
                }
                self.entries[usize::from(current)].next = next;
            }
            self.entries[usize::from(index)].next = self.free;
            self.free = index;
            freed += (range[1] - range[0]) as u64;
        }
        freed
    }

    fn find(&self, range: Range) -> u16 {
        let mut index = self.buckets[bucket(range)];
        while index != NONE {
            let entry = &self.entries[usize::from(index)];
            if entry.range == range {
                return index;
            }
            index = entry.next;
        }
        NONE
    }
}

fn bucket([start, _]: Range) -> usize {
    // 地址通常按对齐成组增长。乘法的高位把递增地址分散到固定桶。
    let bits = BUCKET_COUNT.trailing_zeros();
    start.wrapping_mul(0x9e37_79b9_7f4a_7c15) >> (usize::BITS - bits)
}

pub(crate) fn range_size([start, end]: Range) -> Result<u64> {
    Ok(end.checked_sub(start).ok_or(INTERNAL)? as u64)
}
