use cosmos_foundation::Result;

use crate::{
    NaturalRef, div_rem_natural, natural_div_rem_capacity, natural_from_canonical_limbs, natural_shl_capacity,
    natural_sqrt_rem_capacity, shl_natural, sqrt_rem_natural,
};
use super::{DyadicContext, context::{capacity, invariant}, integer::Value, storage::Storage};

impl<'l> DyadicContext<'l, '_> {
    pub(super) fn power_of_two(&self, exponent: u64) -> Result<Value<'l>> {
        let word = usize::try_from(exponent / 32).map_err(|_| capacity())?;
        let used = word.checked_add(1).ok_or_else(capacity)?;
        let mut storage = Storage::new(used, self)?;
        storage.words_mut()[word] = 1 << (exponent % 32);
        Ok(Value::from_storage(storage, used, false))
    }

    fn shift_left(&self, a: &NaturalRef<'_>, bits: u64) -> Result<Value<'l>> {
        let cap = natural_shl_capacity(a, bits)?;
        let mut storage = Storage::new(cap.limb_capacity(), self)?;
        let used = shl_natural(a, bits, storage.words_mut(), &cap, self.cancel)?.limbs().len();
        Ok(Value::from_storage(storage, used, false))
    }

    /// 返回 floor(n·2^shift/d) 及非零余数事实。余数决定定向上舍入是否增加一格。
    pub(super) fn quotient(&self, n: &[u32], d: &[u32], shift: u64) -> Result<(Value<'l>, bool)> {
        let a = natural_from_canonical_limbs(n, self.cancel)?;
        let b = natural_from_canonical_limbs(d, self.cancel)?;
        let scaled = self.shift_left(&a, shift)?;
        if d == [1] { return Ok((scaled, false)); }
        let a = scaled.reference(self)?;
        let (q_cap, r_cap) = natural_div_rem_capacity(&a, &b)?;
        let mut q = Storage::new(q_cap.limb_capacity(), self)?;
        let mut r = Storage::new(r_cap.limb_capacity(), self)?;
        let (whole, rest) = div_rem_natural(&a, &b, q.words_mut(), r.words_mut(), &q_cap, &r_cap, self.cancel)?;
        let used = whole.limbs().len();
        let inexact = !rest.limbs().is_empty();
        Ok((Value::from_storage(q, used, false), inexact))
    }

    /// 先取整数商再开整数平方根。floor(sqrt(floor(X))) = floor(sqrt(X))。
    /// 仅两阶段余数皆零时恰在内部格点上。原正分母和全部幅值均按原精度传入。
    pub(super) fn root_ratio(&self, n: &[u32], d: &[u32], shift: u64) -> Result<(Value<'l>, bool)> {
        let (whole, inexact_quotient) = self.quotient(n, d, shift)?;
        let x = whole.reference(self)?;
        let (sc, rc, tc) = natural_sqrt_rem_capacity(&x)?;
        let mut root = Storage::new(sc.limb_capacity(), self)?;
        let mut rem = Storage::new(rc.limb_capacity(), self)?;
        let mut threshold = Storage::new(tc.limb_capacity(), self)?;
        let (lower, remainder) =
            sqrt_rem_natural(&x, root.words_mut(), rem.words_mut(), threshold.words_mut(), &sc, &rc, &tc, self.cancel)?;
        let used = lower.limbs().len();
        let inexact = inexact_quotient || !remainder.limbs().is_empty();
        Ok((Value::from_storage(root, used, false), inexact))
    }

    /// 将整数幅值除以 2^shift 并向指定方向取整。丢失的任何位都触发进位许可。
    pub(super) fn downshift(&self, x: &Value<'l>, shift: u64, upper: bool) -> Result<Value<'l>> {
        let words = x.limbs();
        let discard = usize::try_from(shift / 32).map_err(|_| capacity())?.min(words.len());
        let residual = (shift % 32) as u32;
        let (prefix, suffix) = words.split_at(discard);
        let mut inexact = false;
        for part in prefix.chunks(256) {
            self.observe()?;
            if part.iter().any(|&word| word != 0) {
                inexact = true;
                break;
            }
        }
        inexact |= suffix.first().is_some_and(|word| word & ((1 << residual) - 1) != 0);
        let mut storage = Storage::new(suffix.len(), self)?;
        let mut used = 0;
        for (i, &word) in suffix.iter().enumerate() {
            if i % 256 == 0 { self.observe()?; }
            let mut out = word >> residual;
            if residual != 0 { out |= suffix.get(i + 1).copied().unwrap_or(0) << (32 - residual); }
            storage.words_mut()[i] = out;
            if out != 0 { used = i + 1; }
        }
        self.directed(Value::from_storage(storage, used, false), inexact, x.negative, upper)
    }

    pub(super) fn directed(&self, magnitude: Value<'l>, inexact: bool, negative: bool, upper: bool) -> Result<Value<'l>> {
        if magnitude.negative { return Err(invariant()); }
        let magnitude = if inexact && upper != negative { magnitude.step_magnitude(self)? } else { magnitude };
        Ok(if negative { magnitude.opposite() } else { magnitude })
    }
}
