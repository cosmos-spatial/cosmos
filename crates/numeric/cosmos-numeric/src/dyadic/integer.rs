use cosmos_foundation::Result;
use core::cmp::Ordering;

use crate::{
    IntegerSign, NaturalRef, add_natural, compare_natural, natural_add_capacity, natural_from_canonical_limbs,
    natural_mul_capacity, natural_sub_capacity, mul_natural, sub_natural,
};
use super::{DyadicContext, storage::Storage};

/// 私有带符号整数，零只持有空幅值。未缩位中间积也使用该表示。
pub(super) struct Value<'l> {
    pub(super) negative: bool,
    pub(super) used: usize,
    pub(super) storage: Storage<'l>,
}

impl<'l> Value<'l> {
    pub(super) const fn zero() -> Self { Self { negative: false, used: 0, storage: Storage::empty() } }

    pub(super) fn from_storage(storage: Storage<'l>, used: usize, negative: bool) -> Self {
        Self { storage, used, negative: used != 0 && negative }
    }

    pub(super) fn limbs(&self) -> &[u32] { &self.storage.words()[..self.used] }

    pub(super) fn sign(&self) -> IntegerSign {
        if self.used == 0 { IntegerSign::Zero }
        else if self.negative { IntegerSign::Negative }
        else { IntegerSign::Positive }
    }

    pub(super) fn reference(&self, ctx: &DyadicContext<'_, '_>) -> Result<NaturalRef<'_>> {
        natural_from_canonical_limbs(self.limbs(), ctx.cancel)
    }

    pub(super) fn from_limbs(words: &[u32], negative: bool, ctx: &DyadicContext<'l, '_>) -> Result<Self> {
        let mut storage = Storage::new(words.len(), ctx)?;
        for (target, source) in storage.words_mut().chunks_mut(256).zip(words.chunks(256)) {
            ctx.observe()?;
            target[..source.len()].copy_from_slice(source);
        }
        Ok(Self::from_storage(storage, words.len(), negative))
    }

    pub(super) fn try_copy<'o>(&self, ctx: &DyadicContext<'o, '_>) -> Result<Value<'o>> {
        Value::from_limbs(self.limbs(), self.negative, ctx)
    }

    pub(super) fn opposite(mut self) -> Self {
        self.negative = self.used != 0 && !self.negative;
        self
    }

    pub(super) fn cmp(&self, other: &Self, ctx: &DyadicContext<'_, '_>) -> Result<Ordering> {
        ctx.observe()?;
        if self.negative != other.negative { return Ok(other.negative.cmp(&self.negative)); }
        let order = compare_natural(&self.reference(ctx)?, &other.reference(ctx)?, ctx.cancel)?;
        Ok(if self.negative { order.reverse() } else { order })
    }

    pub(super) fn add(&self, other: &Self, subtract: bool, ctx: &DyadicContext<'l, '_>) -> Result<Self> {
        let cancel = ctx.cancel;
        let a = self.reference(ctx)?;
        let b = other.reference(ctx)?;
        let neg_b = other.negative != subtract;
        if self.negative == neg_b {
            let capacity = natural_add_capacity(&a, &b)?;
            let mut output = Storage::new(capacity.limb_capacity(), ctx)?;
            let used = add_natural(&a, &b, output.words_mut(), &capacity, cancel)?.limbs().len();
            return Ok(Self::from_storage(output, used, self.negative));
        }
        let (hi, lo, negative) = match compare_natural(&a, &b, cancel)? {
            Ordering::Greater => (&a, &b, self.negative),
            Ordering::Less => (&b, &a, neg_b),
            Ordering::Equal => return Ok(Self::zero()),
        };
        let capacity = natural_sub_capacity(hi)?;
        let mut output = Storage::new(capacity.limb_capacity(), ctx)?;
        let used = sub_natural(hi, lo, output.words_mut(), &capacity, cancel)?.limbs().len();
        Ok(Self::from_storage(output, used, negative))
    }

    pub(super) fn mul_raw(&self, other: &Self, ctx: &DyadicContext<'l, '_>) -> Result<Self> {
        let a = self.reference(ctx)?;
        let b = other.reference(ctx)?;
        let capacity = natural_mul_capacity(&a, &b)?;
        let mut output = Storage::new(capacity.limb_capacity(), ctx)?;
        let used = mul_natural(&a, &b, output.words_mut(), &capacity, ctx.cancel)?.limbs().len();
        Ok(Self::from_storage(output, used, self.negative != other.negative))
    }

    pub(super) fn step_magnitude(self, ctx: &DyadicContext<'l, '_>) -> Result<Self> {
        let negative = self.negative;
        let unit = Self::from_limbs(&[1], negative, ctx)?;
        self.add(&unit, false, ctx)
    }
}
