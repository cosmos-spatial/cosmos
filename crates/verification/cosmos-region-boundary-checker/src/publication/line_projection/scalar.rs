use crate::error::{capacity_error, observe};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{
    ExactCoordinate, QuadraticInputLimbs, RationalInputLimbs, SupportPredicates, check_quadratic_input, check_rational_input,
};
use cosmos_numeric::{
    FieldArithmetic, NaturalCapacity, QuadraticBranch, QuadraticComparisonCapacity, QuadraticRef,
    RadicalRef, RationalRef, RationalSlot, quadratic_comparison_capacity,
};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use core::cmp::Ordering;

pub(in crate::publication) type Value<'a> = QuadraticInputLimbs<'a>;

pub(in crate::publication) fn as_input<'a>(value: &'a RationalRef<'_, '_>) -> RationalInputLimbs<'a> {
    RationalInputLimbs {
        sign: value.numerator().sign(), numerator: value.numerator().magnitude().limbs(), denominator: value.denominator().limbs(),
    }
}

pub(in crate::publication) struct Scalar<'a> {
    pub(in crate::publication) center: RationalRef<'a, 'a>,
    pub(in crate::publication) radical: Option<(QuadraticBranch, RationalRef<'a, 'a>)>,
}

impl<'a> From<ExactCoordinate<'a>> for Scalar<'a> {
    fn from(value: ExactCoordinate<'a>) -> Self {
        let (center, radical) = value.into_components();
        Self { center, radical }
    }
}

impl<'a> Scalar<'a> {
    pub(in crate::publication) fn input(&self) -> Value<'_> {
        Value { center: as_input(&self.center), radical: self.radical.as_ref().map(|(s, b)| (*s, as_input(b))) }
    }

    pub(in crate::publication) fn quadratic(&self, work: &mut Numbers<'_, '_>) -> Result<QuadraticRef<'_, 'a, 'a>> {
        check_quadratic_input(&self.center, self.radical.as_ref().map(|(s, b)| (*s, b)), work.words.as_mut_slice(), work.cancel)
    }

    /// 带号实根规范化。有理完全平方合入中心，非平方保留分支。
    pub(in crate::publication) fn root(
        center: &RationalRef<'_, '_>, radicand: &RationalRef<'_, '_>, branch: QuadraticBranch,
        [out, root]: [RationalSlot<'a>; 2], spare: RationalSlot<'_>, ops: &mut FieldArithmetic<'_, '_, '_>,
    ) -> Result<Self> {
        let cancel = ops.cancel;
        if let Some(r) = ops.sqrt(radicand, spare)? {
            let center = match branch {
                QuadraticBranch::Negative => ops.sub(center, &r, out)?,
                QuadraticBranch::Positive => ops.add(center, &r, out)?,
            };
            return Ok(Self { center, radical: None });
        }
        Ok(Self { center: center.copy_to(out, cancel)?, radical: Some((branch, radicand.copy_to(root, cancel)?)) })
    }
}

pub(in crate::publication) struct Numbers<'l, 'c> {
    natural: NaturalCapacity,
    scratch: NaturalCapacity,
    pub(in crate::publication) compare: QuadraticComparisonCapacity,
    pub(in crate::publication) words: BudgetedScratch<'l, u32>,
    pub(in crate::publication) cancel: CancellationToken<'c>,
}

impl<'l, 'c> Numbers<'l, 'c> {
    pub(in crate::publication) fn new(bits: u64, ledger: &'l ResourceLedger, cancel: CancellationToken<'c>) -> Result<Self> {
        let natural = NaturalCapacity::for_max_bits(bits)?;
        let scratch = NaturalCapacity::for_max_bits(bits.checked_add(1).ok_or_else(capacity_error)?)?;
        let compare = quadratic_comparison_capacity(bits)?;
        let required = scratch.limb_capacity().checked_mul(4).ok_or_else(capacity_error)?;
        let words = BudgetedScratch::try_allocate_filled(ledger, required.max(compare.amplitude_layout().capacity()), 0, cancel)?;
        Ok(Self { natural, scratch, compare, words, cancel })
    }

    pub(in crate::publication) fn rational<'a>(&mut self, value: RationalInputLimbs<'a>) -> Result<RationalRef<'a, 'a>> {
        check_rational_input(value, self.words.as_mut_slice(), &self.natural, &self.scratch, self.cancel)
    }

    pub(in crate::publication) fn scalar<'a>(&mut self, value: Value<'a>) -> Result<Scalar<'a>> {
        let center = self.rational(value.center)?;
        let radical = value.radical.map(|(s, b)| self.rational(b).map(|r| (s, r))).transpose()?;
        Ok(Scalar { center, radical })
    }

    pub(in crate::publication) fn cmp(&mut self, a: Value<'_>, b: Value<'_>) -> Result<Ordering> {
        observe(self.cancel)?;
        if let Some(order) = super::narrow::compare(a, b) { return Ok(order); }
        let [a, b] = [self.scalar(a)?, self.scalar(b)?];
        self.cmp_refs(&a, &b)
    }

    pub(in crate::publication) fn cmp_refs(&mut self, a: &Scalar<'_>, b: &Scalar<'_>) -> Result<Ordering> {
        observe(self.cancel)?;
        if let Some(order) = super::narrow::compare(a.input(), b.input()) { return Ok(order); }
        self.wide_refs(a, b)
    }

    /// 事件检查直接比较真实有理中心和两侧独立根项，不经生产的定宽分支。
    pub(super) fn wide_cmp(&mut self, a: Value<'_>, b: Value<'_>) -> Result<Ordering> {
        observe(self.cancel)?;
        let [a, b] = [self.scalar(a)?, self.scalar(b)?];
        self.wide_refs(&a, &b)
    }

    fn wide_refs(&mut self, a: &Scalar<'_>, b: &Scalar<'_>) -> Result<Ordering> {
        let rational = [QuadraticRef::rational(&a.center), QuadraticRef::rational(&b.center)];
        let a = radical(a, &rational[0])?;
        let b = radical(b, &rational[1])?;
        SupportPredicates::new(self.words.as_mut_slice(), &self.compare, self.cancel)?.scalars(a, b)
    }
}

fn radical<'a, 'n>(value: &'a Scalar<'n>, rational: &'a QuadraticRef<'a, 'n, 'n>) -> Result<RadicalRef<'a, 'n, 'n>> {
    match &value.radical {
        None => Ok(RadicalRef::from(rational)),
        Some((branch, b)) => RadicalRef::new(&value.center, *branch, b),
    }
}

pub(in crate::publication) fn identical(a: RationalInputLimbs<'_>, b: RationalInputLimbs<'_>, cancel: CancellationToken<'_>) -> Result<bool> {
    if a.sign as u8 != b.sign as u8 { return Ok(false); }
    for (a, b) in [(a.numerator, b.numerator), (a.denominator, b.denominator)] {
        if a.len() != b.len() { return Ok(false); }
        for (a, b) in a.chunks(256).zip(b.chunks(256)) {
            observe(cancel)?;
            if a != b { return Ok(false); }
        }
    }
    Ok(true)
}

pub(in crate::publication) fn identical_value(a: Value<'_>, b: Value<'_>, cancel: CancellationToken<'_>) -> Result<bool> {
    if !identical(a.center, b.center, cancel)? { return Ok(false); }
    match (a.radical, b.radical) {
        (None, None) => Ok(true),
        (Some((s, a)), Some((t, b))) if s as u8 == t as u8 => identical(a, b, cancel),
        _ => Ok(false),
    }
}
