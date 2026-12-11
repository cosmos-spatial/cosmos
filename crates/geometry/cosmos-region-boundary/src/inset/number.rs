use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_numeric::{FieldArithmetic, FieldCell, FieldStorage, IntegerSign, RationalRef, RationalSlot,
    field_integer, multiradical_sign};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use core::cmp::Ordering;

mod bounds;
mod words;
#[cfg(test)]
mod tests;
use words::Words;

/// 坐标为 (constant + Σweight[i] √root[i]) / denominator，分母严格为正。
#[derive(Clone, Copy, Debug)]
pub struct Coordinate {
    pub(super) constant: i128,
    pub(super) weights: [i64; 2],
    pub(super) roots: [u64; 2],
    pub(super) denominator: u64,
}

impl Coordinate {
    pub fn integer(value: i64) -> Self {
        Self { constant: i128::from(value), weights: [0; 2], roots: [1; 2], denominator: 1 }
    }
    pub fn parts(self) -> (i128, [i64; 2], [u64; 2], u64) {
        (self.constant, self.weights, self.roots, self.denominator)
    }

    /// 转接只在开边的实际载体均有理后使用。平方根为整数时可直接折叠。
    pub fn rational_numerator(self) -> Option<i128> {
        self.weights.into_iter().zip(self.roots).try_fold(self.constant, |n, (weight, d)| {
            if weight == 0 { return Some(n); }
            let root = d.isqrt();
            (root * root == d).then(|| n + i128::from(weight) * i128::from(root))
        })
    }
}

const WIDTH: usize = 400;
const COUNT: usize = 24;

/// 每次调用复用一份定容根式幅值区。按实际符号分支进入有限递归。
pub struct Exact<'l, 'c> {
    words: BudgetedScratch<'l, u32>,
    pub cancel: CancellationToken<'c>,
}

impl<'l, 'c> Exact<'l, 'c> {
    pub fn control_bytes() -> u64 {
        core::mem::size_of::<(
            [FieldStorage<'_, COUNT>; 2], [FieldStorage<'_, 13>; 5], [FieldArithmetic<'_, '_, '_>; 7],
            [RationalSlot<'_>; 32], [RationalRef<'_, '_>; 68], [Option<RationalRef<'_, '_>>; 24],
            [FieldCell<'_>; 4], [Words; 16], [i128; 22], [usize; 32], [Result<Ordering>; 24],
            [CancellationToken<'_>; 18], [Result<FieldStorage<'_, COUNT>>; 2],
        )>() as u64
    }

    pub fn new(ledger: &'l ResourceLedger, cancel: CancellationToken<'c>) -> Result<Self> {
        let capacity = FieldStorage::<COUNT>::words([WIDTH; COUNT], WIDTH)?;
        let words = BudgetedScratch::try_allocate_filled(ledger, capacity, 0, cancel)?;
        Ok(Self { words, cancel })
    }

    pub fn observe(&self) -> Result<()> {
        if self.cancel.is_cancelled() { Err(Error::new(ErrorCode::Cancelled)) } else { Ok(()) }
    }

    /// 精确比较两个最多双根的横坐标。清分母不要求根基独立。
    pub fn compare(&mut self, a: Coordinate, b: Coordinate) -> Result<Ordering> {
        self.observe()?;
        let ad = a.denominator;
        let bd = b.denominator;
        if let (Some(a), Some(b)) = (a.rational_numerator(), b.rational_numerator()) {
            if let (Some(a), Some(b)) = (a.checked_mul(i128::from(bd)), b.checked_mul(i128::from(ad))) {
                return Ok(a.cmp(&b));
            }
        }
        let terms = [
            (i128::from(a.weights[0]) * i128::from(bd), a.roots[0]),
            (i128::from(a.weights[1]) * i128::from(bd), a.roots[1]),
            (-i128::from(b.weights[0]) * i128::from(ad), b.roots[0]),
            (-i128::from(b.weights[1]) * i128::from(ad), b.roots[1]),
        ];
        if let Some(order) = a.constant.checked_mul(i128::from(bd))
            .and_then(|n| n.checked_sub(b.constant.checked_mul(i128::from(ad))?))
            .and_then(|constant| bounds::sign(constant, &terms))
        {
            return Ok(order);
        }
        self.sign(Words::product(a.constant, bd), Words::product(b.constant, ad), &terms)
    }

    pub(super) fn linear(&mut self, constant: i128, terms: &[(i128, u64)]) -> Result<Ordering> {
        self.observe()?;
        if let Some(n) = terms.iter().try_fold(constant, |n, &(c, d)| {
            if c == 0 { return Some(n); }
            let root = d.isqrt();
            if root * root != d { return None; }
            n.checked_add(c.checked_mul(i128::from(root))?)
        }) {
            return Ok(n.cmp(&0));
        }
        if let Some(order) = bounds::sign(constant, terms) { return Ok(order); }
        self.sign(Words::new(constant), Words::new(0), terms)
    }

    fn sign(&mut self, a: Words, b: Words, input: &[(i128, u64)]) -> Result<Ordering> {
        let cancel = self.cancel;
        let mut terms = [(0i128, 1u64); 4];
        let mut count = 0;
        for &(weight, root) in input {
            if weight == 0 { continue; }
            if let Some(i) = terms[..count].iter().position(|&(_, d)| d == root)
                && let Some(sum) = terms[i].0.checked_add(weight)
            {
                terms[i].0 = sum;
            } else {
                terms[count] = (weight, root);
                count += 1;
            }
        }
        let mut kept = 0;
        for i in 0..count {
            if terms[i].0 != 0 {
                terms[kept] = terms[i];
                kept += 1;
            }
        }
        let count = kept;
        let mut storage = FieldStorage::<COUNT>::from_buffer(self.words.as_mut_slice(), [WIDTH; COUNT], WIDTH)?;
        let (coefficients, sign_slots) = storage.slots.split_at_mut(11);
        let [base, remainder @ ..] = coefficients else { return Err(invariant()); };
        let sign_slots: &mut [RationalSlot<'_>; 13] = sign_slots.try_into().map_err(|_| invariant())?;
        let mut evaluate = FieldStorage {
            slots: sign_slots.each_mut().map(RationalSlot::reborrow),
            arithmetic: storage.arithmetic.reborrow(),
        };
        let a = a.view(cancel)?;
        let b = b.view(cancel)?;
        let center = FieldArithmetic { workspace: &mut evaluate.arithmetic, cancel }.sub(&a, &b, base.reborrow())?;
        let weights = terms.map(|(w, _)| Words::new(w));
        let roots = terms.map(|(_, d)| Words::new(i128::from(d)));
        let [a, b, c, d] = weights.each_ref().map(|w| w.view(cancel));
        let weights = [a?, b?, c?, d?];
        let [a, b, c, d] = roots.each_ref().map(|w| w.view(cancel));
        let roots = [a?, b?, c?, d?];
        let zero = field_integer(IntegerSign::Zero, &[], cancel)?;
        let table = [&center, &weights[0], &weights[1], &zero, &weights[2], &zero, &zero, &zero];
        let [ra, rb, rc, _] = roots.each_ref();
        let s = multiradical_sign(&[ra, rb, rc][..count.min(3)], &table[..1 << count.min(3)], &mut evaluate, cancel)?;
        if count < 4 { return Ok(s); }
        let t = terms[3].0.cmp(&0);
        if s == Ordering::Equal { return Ok(t); }
        if s == t { return Ok(s); }

        // A 与第四根项异号。只比较 A²−d²D，平方差仍在原前三根基；
        // 相关根和消去由真实正根求值裁决，共轭值无须可逆。
        let [acc, mul, weighted, tmp, c1, c2, c3, c4, c5, c6] = remainder else { return Err(invariant()); };
        let mut ops = FieldArithmetic { workspace: &mut evaluate.arithmetic, cancel };
        let mut constant = FieldCell::new(acc.reborrow());
        constant.assign(&ops.mul(&center, &center, mul.reborrow())?, cancel)?;
        for (i, (w, root)) in weights.iter().zip(&roots).enumerate() {
            let squared = ops.mul(w, w, mul.reborrow())?;
            let value = ops.mul(&squared, root, weighted.reborrow())?;
            let previous = constant.value(cancel)?;
            let sum = if i == 3 { ops.sub(&previous, &value, tmp.reborrow())? }
                else { ops.add(&previous, &value, tmp.reborrow())? };
            constant.assign(&sum, cancel)?;
        }
        let c0 = constant.value(cancel)?;
        let [p, q, r, _] = weights.each_ref();
        let c1 = twice_product(&center, p, c1.reborrow(), mul, &mut ops)?;
        let c2 = twice_product(&center, q, c2.reborrow(), mul, &mut ops)?;
        let c3 = twice_product(p, q, c3.reborrow(), mul, &mut ops)?;
        let c4 = twice_product(&center, r, c4.reborrow(), mul, &mut ops)?;
        let c5 = twice_product(p, r, c5.reborrow(), mul, &mut ops)?;
        let c6 = twice_product(q, r, c6.reborrow(), mul, &mut ops)?;
        let delta = multiradical_sign(&[ra, rb, rc], &[&c0, &c1, &c2, &c3, &c4, &c5, &c6, &zero],
            &mut evaluate, cancel)?;
        Ok(if s == Ordering::Less { delta.reverse() } else { delta })
    }
}

fn twice_product<'o>(
    a: &RationalRef<'_, '_>, b: &RationalRef<'_, '_>,
    out: RationalSlot<'o>, scratch: &mut RationalSlot<'_>, ops: &mut FieldArithmetic<'_, '_, '_>,
) -> Result<RationalRef<'o, 'o>> {
    let value = ops.mul(a, b, scratch.reborrow())?;
    ops.add(&value, &value, out)
}

fn invariant() -> Error { Error::new(ErrorCode::InternalInvariantViolation) }
