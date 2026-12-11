//! 过实际端点的载体、源圆的极值以及已知正半径的位移。
mod angle;
mod generated;

use super::{Carrier, Point, source::positive_sqrt};
use crate::algebraic::general::{evaluate::Evaluator, numbers::{Numbers, Value}};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_numeric::RadicalWorkspace;
use cosmos_runtime::ResourceLedger;
use core::cmp::Ordering;

pub(in crate::algebraic::general) struct Geometry<'l, 'c> {
    pub(in crate::algebraic::general) numbers: Numbers<'l>,
    pub(in crate::algebraic::general) eval: Evaluator<'l, 'c>,
    ledger: &'l ResourceLedger,
}

impl<'l, 'c> Geometry<'l, 'c> {
    pub(in crate::algebraic::general) fn new(ledger: &'l ResourceLedger, cancel: CancellationToken<'c>) -> Result<Self> {
        Ok(Self { numbers: Numbers::new(ledger)?, eval: Evaluator::new(ledger, cancel), ledger })
    }

    pub(in crate::algebraic::general) fn cmp(&mut self, a: Value, b: Value) -> Result<Ordering> {
        self.eval.compare(&self.numbers, a, b)
    }

    pub(in crate::algebraic::general) fn cmp_point(&mut self, a: Point, b: Point) -> Result<Ordering> {
        let x = self.cmp(a[0], b[0])?;
        if x == Ordering::Equal { self.cmp(a[1], b[1]) } else { Ok(x) }
    }

    pub(in crate::algebraic::general) fn sign(&mut self, a: Value) -> Result<Ordering> {
        self.eval.sign(&self.numbers, a)
    }

    pub(in crate::algebraic::general) fn integer(&mut self, n: i64) -> Result<Value> {
        self.numbers.integer(n, self.eval.cancel)
    }

    pub(in crate::algebraic::general) fn with_base<const N:usize,T>(
        &mut self, values:[Value;N], rows:usize,
        mut use_values:impl FnMut(&mut RadicalWorkspace<'_, '_,'_>,[usize;N]) -> Result<T>,
    ) -> Result<T> {
        let zero = self.numbers.get(*values.first().ok_or_else(crate::error::rejected)?)?;
        let mut input = [zero;N];
        for (slot,value) in input.iter_mut().zip(values) { *slot=self.numbers.get(value)?; }
        self.eval.run(input,rows,|w,_,values| use_values(w,values.map(|x|x.numerator.constant)))
    }

    pub(in crate::algebraic::general) fn sqrt_rational(&mut self, value: Value) -> Result<Value> {
        positive_sqrt(value, &mut self.numbers, self.ledger, self.eval.cancel)
    }

    /// @brief 圆的东、北、西、南绝对点，按逆时针顺序。
    pub(in crate::algebraic::general) fn cardinal(&mut self, center: Point, radius: Value) -> Result<[Point; 4]> {
        let [h, k] = center;
        let [east, north, west, south] = self.eval.construct_base(
            &mut self.numbers, [h, k, radius], 24,
            |w, [h, k, r]| Ok([w.add(h, r)?, w.add(k, r)?, w.sub(h, r)?, w.sub(k, r)?]),
        )?;
        Ok([[east, k], [h, north], [west, k], [h, south]])
    }
}
