//! 有限根式分式。分母保持真值严格正，根内数追加在同一个根式空间。
use super::{arena::{Arena, Id}, range::Range};
use super::super::numbers::ValueRef;
use crate::error::require;
use cosmos_foundation::Result;
use core::cmp::Ordering::{self, Equal, Less};

#[derive(Clone, Copy)]
pub(super) struct Scalar(pub(super) [Id; 2]);

impl Scalar {
    pub(super) const ZERO: Self = Self([0, 1]);
    pub(super) const ONE: Self = Self([1, 1]);

    pub(super) fn integer(w: &mut Arena<'_, '_>, n: i128) -> Result<Self> { Ok(Self([w.integer(n)?, 1])) }

    pub(super) fn import(w: &mut Arena<'_, '_>, v: ValueRef<'_>) -> Result<Self> {
        let mut roots = [1; 2];
        for (i, root) in roots.iter_mut().enumerate().take(v.root_count()) {
            let r = w.rational(v.root(i)?)?;
            *root = w.sqrt(r)?;
        }
        let mut expressions = [0; 4];
        for (part, expression) in expressions.iter_mut().enumerate() {
            for mask in 0..(1 << v.root_count()) {
                let mut term = w.rational(v.coefficient(part, mask)?)?;
                for (i, root) in roots.into_iter().enumerate() {
                    if mask & (1 << i) != 0 { term = w.mul(term, root)?; }
                }
                *expression = w.add(*expression, term)?;
            }
        }
        let [constant, weight, radicand, denominator] = expressions;
        let numerator = if weight == 0 { constant } else {
            let root = w.sqrt(radicand)?;
            let weighted = w.mul(weight, root)?;
            w.add(constant, weighted)?
        };
        Ok(Self([numerator, denominator]))
    }

    pub(super) fn range(self, w: &Arena<'_, '_>) -> Option<Range> {
        let [p, q] = self.0;
        if q == 1 { w.range(p) } else { w.range(p)?.div(w.range(q)?) }
    }

    pub(super) fn sign(self, w: &mut Arena<'_, '_>) -> Result<Ordering> { w.sign(self.0[0]) }

    pub(super) fn compare(self, w: &mut Arena<'_, '_>, b: Self) -> Result<Ordering> {
        if let Some(order) = self.range(w).zip(b.range(w)).and_then(|(a, b)| a.compare(b)) { return Ok(order); }
        let [a, b] = cross(w, self, b)?;
        let diff = w.sub(a, b)?;
        w.sign(diff)
    }

    pub(super) fn neg(self, w: &mut Arena<'_, '_>) -> Result<Self> { Ok(Self([w.sub(0, self.0[0])?, self.0[1]])) }

    pub(super) fn add(self, w: &mut Arena<'_, '_>, b: Self) -> Result<Self> {
        if self.0[0] == 0 { return Ok(b); }
        if b.0[0] == 0 { return Ok(self); }
        let [a0, b0] = cross(w, self, b)?;
        let d = denominator(w, self, b)?;
        Ok(Self([w.add(a0, b0)?, d]))
    }

    pub(super) fn sub(self, w: &mut Arena<'_, '_>, b: Self) -> Result<Self> {
        if b.0[0] == 0 { return Ok(self); }
        if self.0 == b.0 { return Ok(Self::ZERO); }
        let [a0, b0] = cross(w, self, b)?;
        let d = denominator(w, self, b)?;
        let n = w.sub(a0, b0)?;
        Ok(if n == 0 { Self::ZERO } else { Self([n, d]) })
    }

    pub(super) fn mul(self, w: &mut Arena<'_, '_>, b: Self) -> Result<Self> {
        let n = w.mul(self.0[0], b.0[0])?;
        if n == 0 { return Ok(Self::ZERO); }
        Ok(Self([n, w.mul(self.0[1], b.0[1])?]))
    }

    pub(super) fn div(self, w: &mut Arena<'_, '_>, b: Self) -> Result<Self> {
        let order = b.sign(w)?;
        require(order != Equal)?;
        if self.0 == b.0 { return Ok(Self::ONE); }
        let [n, d] = [w.mul(self.0[0], b.0[1])?, w.mul(self.0[1], b.0[0])?];
        if n == 0 { return Ok(Self::ZERO); }
        Ok(Self(if order == Less { [w.sub(0, n)?, w.sub(0, d)?] } else { [n, d] }))
    }

    /// @pre 分子非负，分母严格正。√(P/Q)=√(P·Q)/Q。
    pub(super) fn sqrt(self, w: &mut Arena<'_, '_>) -> Result<Self> {
        let [p, q] = self.0;
        let product = w.mul(p, q)?;
        let root = w.sqrt(product)?;
        Ok(if root == 0 { Self::ZERO } else { Self([root, q]) })
    }

    pub(super) fn square(self, w: &mut Arena<'_, '_>) -> Result<Self> { self.mul(w, self) }
}

fn cross(w: &mut Arena<'_, '_>, a: Scalar, b: Scalar) -> Result<[Id; 2]> {
    if a.0[1] == b.0[1] { Ok([a.0[0], b.0[0]]) }
    else { Ok([w.mul(a.0[0], b.0[1])?, w.mul(b.0[0], a.0[1])?]) }
}

fn denominator(w: &mut Arena<'_, '_>, a: Scalar, b: Scalar) -> Result<Id> {
    if a.0[1] == b.0[1] { Ok(a.0[1]) } else { w.mul(a.0[1], b.0[1]) }
}
