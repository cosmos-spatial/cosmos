//! 二进制角提升的受控自然数圈计数。

use super::{
    complex_table::{AlgebraWork, ComplexTable},
    invariant, phase_order,
};
use crate::{ArcDirection, overlap_preflight::observe};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_numeric::{NaturalRef, RadicalTable, RationalRef, natural_from_canonical_limbs};
use core::cmp::Ordering;

pub(super) struct TurnCount<'a> {
    words: &'a mut [u32],
    used: usize,
}

impl<'a> TurnCount<'a> {
    pub(super) fn new(words: &'a mut [u32]) -> Self {
        Self { words, used: 0 }
    }

    pub(super) fn value(&self, cancel: CancellationToken<'_>) -> Result<NaturalRef<'_>> {
        natural_from_canonical_limbs(&self.words[..self.used], cancel)
    }

    // 从低到高计算 2c+lift 或 c+lift；只在进位非零时扩前缀。
    fn carry(&mut self, twice: bool, lift: bool, cancel: CancellationToken<'_>) -> Result<()> {
        observe(cancel)?;
        let mut carry = u64::from(lift);
        if !twice && carry == 0 {
            return Ok(());
        }
        for chunk in self.words[..self.used].chunks_mut(256) {
            observe(cancel)?;
            for word in chunk {
                let value = (u64::from(*word) << usize::from(twice)) + carry;
                *word = value as u32;
                carry = value >> 32;
                if !twice && carry == 0 {
                    return Ok(());
                }
            }
        }
        if carry != 0 {
            let word = self
                .words
                .get_mut(self.used)
                .ok_or_else(|| Error::new(ErrorCode::RepresentationCapacityExceeded))?;
            *word = carry as u32;
            self.used += 1;
        }
        Ok(())
    }
}

/// 对正指数计算相位和整圈数。不缓存幂表，两个复槽顺序交换使用。
/// n 位指数执行 n−1 次平方及至多 n−1 次乘原相位。圈数只读写实际有效前缀。
/// 每次乘法后严格比较新、旧相位，乘积落在 1 且原值非切口时应进位。
pub(super) fn power<'s>(
    base: &ComplexTable<'_>,
    exponent: &NaturalRef<'_>,
    direction: ArcDirection,
    roots: &[&RationalRef<'_, '_>],
    current: &mut ComplexTable<'s>,
    staging: &mut ComplexTable<'s>,
    cross: &mut RadicalTable<'_>,
    turns: &mut TurnCount<'_>,
    scratch: &mut AlgebraWork<'_, '_, '_>,
) -> Result<()> {
    let cancel = scratch.ops.cancel;
    let Some((top, lower)) = exponent.limbs().split_last() else {
        return Err(invariant());
    };
    current.copy_from(base, cancel)?;
    let top_bits = u32::BITS - top.leading_zeros();
    let head = (0..top_bits - 1).rev().map(|bit| (top >> bit) & 1);
    let tail = lower
        .iter()
        .rev()
        .flat_map(|word| (0..32).rev().map(move |bit| (word >> bit) & 1));
    for bit in head.chain(tail) {
        observe(cancel)?;
        staging.multiply(current, current, roots, scratch.products, &mut scratch.ops)?;
        let lift = phase_order::compare(staging, current, direction, roots, cross, scratch)?
            == Ordering::Less;
        turns.carry(true, lift, cancel)?;
        core::mem::swap(current, staging);
        if bit != 0 {
            staging.multiply(current, base, roots, scratch.products, &mut scratch.ops)?;
            let lift = phase_order::compare(staging, current, direction, roots, cross, scratch)?
                == Ordering::Less;
            turns.carry(false, lift, cancel)?;
            core::mem::swap(current, staging);
        }
    }
    Ok(())
}
