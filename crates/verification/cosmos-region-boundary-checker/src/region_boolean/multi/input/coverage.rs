//! 原生入口在首个动态目录申请前核算仍活的输入。地址在同步借用结束时失去意义。
use crate::{PublishedRegion, error::{capacity_error, observe}};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use core::{mem::size_of, ptr};

const SLOTS: usize = 128;
type Key = [usize; 2];
type Entry<'a> = (Key, Option<&'a PublishedRegion>);

pub(super) fn control_bytes() -> u64 {
    size_of::<([Entry<'_>; SLOTS], [Entry<'_>; 6], [Option<Key>; 6], [u64; 18], [usize; 18])>() as u64
}

pub(super) fn available<const N: usize>(limit: u64, charges: [u64; N]) -> Result<u64> {
    charges.into_iter().try_fold(limit, |left, charge| left.checked_sub(charge).ok_or_else(budget))
}

pub(super) fn source_key(input: &PublishedRegion) -> Result<Key> {
    let [_, control] = input.borrowed_allocation_ranges()?;
    Ok([control[0], ptr::from_ref(input).addr()])
}

pub(super) fn source_bytes(input: &PublishedRegion, same_allocation: bool) -> Result<u64> {
    if same_allocation { Ok(size_of::<PublishedRegion>() as u64) } else { input.borrowed_bytes() }
}

/// 相邻重复先去除。按地址单调的目录一次得出真实值，乱序目录的相邻去重值仍是安全上界。
/// 快路径 O(M) 且无动态申请。仅当该上界不能放行时进入固定容量后备。
pub(super) fn before_allocation<'a>(
    sources: impl Iterator<Item = &'a PublishedRegion> + Clone, available: u64, cancel: CancellationToken<'_>,
) -> Result<u64> {
    let mut last = None;
    let mut ascending = true;
    let mut descending = true;
    let mut bytes = 0u64;
    for source in sources.clone() {
        observe(cancel)?;
        let key = source_key(source)?;
        if last == Some(key) { continue; }
        if let Some(last) = last {
            ascending &= last <= key;
            descending &= last >= key;
        }
        bytes = bytes.saturating_add(source_bytes(source, last.is_some_and(|p: Key| p[0] == key[0]))?);
        last = Some(key);
    }
    if bytes <= available { return Ok(bytes); }
    if ascending || descending { return Err(budget()); }
    exact(sources, available, cancel)
}

/// 每轮按 (共享申请, 内联持有者) 递增取后续最多 SLOTS 个不同身份，不保存几何。
/// M 为原出现数，U 为实际不同持有者数。最坏 O(M·ceil((U+1)/SLOTS)) 次访问，
/// 每次的二分查找和最多 SLOTS 个槽移位均有固定上界。实际计量一超限即退出。
fn exact<'a>(
    sources: impl Iterator<Item = &'a PublishedRegion> + Clone, available: u64, cancel: CancellationToken<'_>,
) -> Result<u64> {
    let mut last: Option<Key> = None;
    let mut bytes = 0u64;
    loop {
        let mut slots = [([0; 2], None); SLOTS];
        let mut len = 0;
        for source in sources.clone() {
            observe(cancel)?;
            let key = source_key(source)?;
            if last.is_some_and(|p| p >= key) || (len == SLOTS && key >= slots[SLOTS - 1].0) { continue; }
            let Err(position) = slots[..len].binary_search_by_key(&key, |entry| entry.0) else { continue; };
            len = (len + 1).min(SLOTS);
            slots.copy_within(position..len - 1, position + 1);
            slots[position] = (key, Some(source));
        }
        for (key, source) in slots[..len].iter().copied() {
            observe(cancel)?;
            let source = source.ok_or_else(capacity_error)?;
            let cost = source_bytes(source, last.is_some_and(|p| p[0] == key[0]))?;
            bytes = bytes.checked_add(cost).ok_or_else(capacity_error)?;
            if bytes > available { return Err(budget()); }
            last = Some(key);
        }
        if len < SLOTS { return Ok(bytes); }
    }
}

fn budget() -> Error { Error::new(ErrorCode::BudgetExceeded) }
