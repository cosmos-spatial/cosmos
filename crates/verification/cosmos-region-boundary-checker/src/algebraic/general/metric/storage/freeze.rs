//! 过滤最终表达式可达子图，按压缩后的索引和幅值位置独立复读冻结传输。
use super::{Layout, STRIDE};
use crate::algebraic::general::metric::arena::{Arena, Binary, Id, Kind, word};
use crate::error::{capacity_error, observe, rejected, require};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_memory::BufferLayout;
use cosmos_runtime::{BudgetedBuffer, PreparedResult, ResourceLedger};

#[derive(Clone, Copy, Default)]
struct Slot {
    reachable: bool,
    index: Id,
    word_start: u32,
}

pub(in crate::algebraic::general::metric) fn prepare<'l, const N: usize>(
    w: &Arena<'_, '_>, roots: [Id; N], ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<PreparedResult<'l, u32>> {
    let mut slots = super::super::super::buffer::filled(ledger, w.mark()[0], Slot::default(), cancel)?;
    let slots = slots.as_mut_slice();
    for id in roots { slots.get_mut(id as usize).ok_or_else(rejected)?.reachable = true; }
    for (slot, kind) in w.kinds().enumerate().rev() {
        observe(cancel)?;
        if slots[slot].reachable {
            for child in kind.children().into_iter().flatten() { slots[child as usize].reachable = true; }
        }
    }

    let (mut count, mut digits) = (0usize, 0usize);
    for (slot, kind) in slots.iter_mut().zip(w.kinds()) {
        observe(cancel)?;
        if !slot.reachable { continue; }
        slot.index = word(count)?;
        count += 1;
        if let Kind::Rational { length, .. } = kind {
            slot.word_start = word(digits)?;
            digits = digits.checked_add(length as usize).ok_or_else(capacity_error)?;
        }
    }
    let length = count.checked_mul(STRIDE).and_then(|n| n.checked_add(1)?.checked_add(N)?.checked_add(digits))
        .ok_or_else(capacity_error)?;
    let roots = roots.map(|id| slots[id as usize].index);
    let mut data = BudgetedBuffer::try_allocate(ledger, BufferLayout::for_capacity(length as u64)?)?;
    let mut loan = data.loan();
    loan.append(word(count)?)?;
    for id in roots { loan.append(id)?; }
    for (slot, kind) in slots.iter().zip(w.kinds()) {
        observe(cancel)?;
        if slot.reachable {
            for field in encode(kind, slot, slots)? { loan.append(field)?; }
        }
    }
    for (slot, kind) in slots.iter().zip(w.kinds()) {
        observe(cancel)?;
        if slot.reachable && let Kind::Rational { start, length } = kind {
            for chunk in limbs(w.words(), start, length)?.chunks(256) {
                observe(cancel)?;
                for &field in chunk { loan.append(field)?; }
            }
        }
    }
    let frozen = data.freeze(length).map_err(|(error, _)| error)?;
    let out = Layout::<N>::read(frozen.as_slice())?;
    require(*out.ids == roots && out.nodes.len() / STRIDE == count && out.words.len() == digits)?;
    for (slot, kind) in slots.iter().zip(w.kinds()) {
        observe(cancel)?;
        if !slot.reachable { continue; }
        // 从冻结布局解码实际操作和两个前驱，按原拓扑逐个核对，避免沿用生产编码的标签映射。
        let child = |id: Id| -> Result<Id> {
            let target = slots.get(id as usize).ok_or_else(rejected)?;
            require(target.reachable && target.index < slot.index)?;
            Ok(target.index)
        };
        match (kind, out.kind(slot.index)?) {
            (Kind::Rational { length, .. }, Kind::Rational { start, length: n }) =>
                require(start == slot.word_start && length == n)?,
            (Kind::Sqrt(id), Kind::Sqrt(actual)) => require(child(id)? == actual)?,
            (Kind::Binary(op, x, y), Kind::Binary(actual, left, right)) => {
                require(matches!((op,actual), (Binary::Add,Binary::Add) |
                    (Binary::Sub,Binary::Sub) | (Binary::Mul,Binary::Mul)))?;
                require(child(x)? == left && child(y)? == right)?;
            }
            _ => return Err(rejected()),
        }
        if let Kind::Rational { start, length } = kind {
            let input = limbs(w.words(), start, length)?;
            let readback = limbs(out.words, slot.word_start, length)?;
            for (a, b) in input.chunks(256).zip(readback.chunks(256)) {
                observe(cancel)?;
                require(a == b)?;
            }
        }
    }
    frozen.try_prepare_shared().map_err(|(error, _)| error)
}

fn encode(kind: Kind, slot: &Slot, map: &[Slot]) -> Result<[u32; STRIDE]> {
    let id = |source: Id| {
        let target = map.get(source as usize).ok_or_else(rejected)?;
        require(target.reachable && target.index < slot.index)?;
        Ok(target.index)
    };
    Ok(match kind {
        Kind::Rational { length, .. } => [0, slot.word_start, length],
        Kind::Binary(Binary::Add, a, b) => [1, id(a)?, id(b)?],
        Kind::Binary(Binary::Sub, a, b) => [2, id(a)?, id(b)?],
        Kind::Binary(Binary::Mul, a, b) => [3, id(a)?, id(b)?],
        Kind::Sqrt(r) => [4, id(r)?, 0],
    })
}

fn limbs(words: &[u32], start: u32, length: u32) -> Result<&[u32]> {
    words.get(start as usize..).and_then(|tail| tail.get(..length as usize)).ok_or_else(rejected)
}
