use crate::error::overflow;
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{QuadraticInputLimbs, RationalInputLimbs, check_quadratic_input, check_rational_input};
use cosmos_numeric::{
    NaturalCapacity, QuadraticBranch, QuadraticRef, RationalRef, integer_from_parts, natural_from_canonical_limbs,
};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

pub(super) struct Coordinate<'a> {
    center: RationalRef<'a, 'a>,
    root: Option<(QuadraticBranch, RationalRef<'a, 'a>)>,
}

/// 两种数值工厂顺序使用同一块幅值区。扩大前先归还旧块，按所需实际字宽申请。
pub(super) struct Numbers<'l, 'c> {
    words: Option<BudgetedScratch<'l, u32>>,
    ledger: &'l ResourceLedger,
    cancel: CancellationToken<'c>,
    carrier_bits: u64,
    endpoint_bits: u64,
}

impl<'l, 'c> Numbers<'l, 'c> {
    pub(super) fn new(ledger: &'l ResourceLedger, cancel: CancellationToken<'c>) -> Self {
        Self { words: None, ledger, cancel, carrier_bits: 1, endpoint_bits: 1 }
    }

    pub(super) fn bits(&self) -> [u64; 2] { [self.carrier_bits, self.endpoint_bits] }

    pub(super) fn carrier<'a>(&mut self, input: RationalInputLimbs<'a>) -> Result<RationalRef<'a, 'a>> {
        let value = self.rational(input)?;
        self.carrier_bits = self.carrier_bits.max(bits(&value));
        Ok(value)
    }

    pub(super) fn coordinate<'a>(&mut self, input: QuadraticInputLimbs<'a>) -> Result<Coordinate<'a>> {
        let center = self.rational(input.center)?;
        self.endpoint_bits = self.endpoint_bits.max(bits(&center));
        let root = if let Some((branch, input)) = input.radical {
            let value = self.rational(input)?;
            self.endpoint_bits = self.endpoint_bits.max(bits(&value));
            Some((branch, value))
        } else { None };
        Ok(Coordinate { center, root })
    }

    pub(super) fn view<'s, 'a>(&mut self, value: &'s Coordinate<'a>) -> Result<QuadraticRef<'s, 'a, 'a>> {
        let root = value.root.as_ref().map(|(branch, radicand)| (*branch, radicand));
        let width = if let Some((_, radicand)) = root {
            let (s, r, c) = cosmos_numeric::rational_square_capacity(radicand)?;
            s.limb_capacity().checked_add(r.limb_capacity())
                .and_then(|n| n.checked_add(c.limb_capacity())).ok_or_else(overflow)?
        } else { 0 };
        let cancel = self.cancel;
        check_quadratic_input(&value.center, root, self.work(width)?, cancel)
    }

    fn rational<'a>(&mut self, input: RationalInputLimbs<'a>) -> Result<RationalRef<'a, 'a>> {
        let cancel = self.cancel;
        if input.denominator == [1] {
            let n = natural_from_canonical_limbs(input.numerator, cancel)?;
            let d = natural_from_canonical_limbs(input.denominator, cancel)?;
            return RationalRef::from_unit_denominator(integer_from_parts(input.sign, n, cancel)?, d, cancel);
        }
        let bits = limb_bits(input.numerator)?.max(limb_bits(input.denominator)?);
        let capacity = NaturalCapacity::for_max_bits(bits)?;
        let scratch = NaturalCapacity::for_max_bits(bits.checked_add(1).ok_or_else(overflow)?)?;
        let width = scratch.limb_capacity().checked_mul(4).ok_or_else(overflow)?;
        check_rational_input(input, self.work(width)?, &capacity, &scratch, cancel)
    }

    fn work(&mut self, width: usize) -> Result<&mut [u32]> {
        let have = self.words.as_ref().map_or(0, |words| words.as_slice().len());
        if have < width {
            drop(self.words.take());
            self.words = Some(BudgetedScratch::try_allocate_filled(self.ledger, width, 0, self.cancel)?);
        }
        Ok(self.words.as_mut().map_or(&mut [], BudgetedScratch::as_mut_slice))
    }
}

fn bits(value: &RationalRef<'_, '_>) -> u64 {
    value.numerator().magnitude().bit_len().max(value.denominator().bit_len())
}

fn limb_bits(value: &[u32]) -> Result<u64> {
    let Some((&high, lower)) = value.split_last() else { return Ok(1); };
    u64::try_from(lower.len()).ok().and_then(|n| n.checked_mul(32))
        .and_then(|n| n.checked_add(u64::from(32 - high.leading_zeros())))
        .map(|n| n.max(1)).ok_or_else(overflow)
}
