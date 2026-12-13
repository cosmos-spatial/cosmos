//! 单一外根的有序对，仅对本次独占表有效。没有共轭除法。

use crate::segment_profile::{self, Square};
use core::cmp::Ordering;
use cosmos_foundation::{CancellationToken, Result};
use cosmos_numeric::{RadicalExpression, RadicalWorkspace};

pub(super) type Work<'s, 'r, 'c> = RadicalWorkspace<'s, 'r, 'c>;

/// a+b√Δ 的两行，Δ 由同一次源参数展开统一给定。
#[derive(Clone, Copy)]
pub(super) struct Value {
    pub a: usize,
    pub b: usize,
}

impl Value {
    pub fn add(self, w: &mut Work<'_, '_, '_>, rhs: Self) -> Result<Self> {
        Ok(Self { a: w.add(self.a, rhs.a)?, b: w.add(self.b, rhs.b)? })
    }

    pub fn sub(self, w: &mut Work<'_, '_, '_>, rhs: Self) -> Result<Self> {
        Ok(Self { a: w.sub(self.a, rhs.a)?, b: w.sub(self.b, rhs.b)? })
    }

    pub fn times(self, w: &mut Work<'_, '_, '_>, row: usize) -> Result<Self> {
        Ok(Self { a: w.mul(self.a, row)?, b: w.mul(self.b, row)? })
    }

    pub fn scale(self, w: &mut Work<'_, '_, '_>, k: i128, cancel: CancellationToken<'_>) -> Result<Self> {
        let scalar = segment_profile::row(w, Square::integer(k), 0, cancel)?;
        self.times(w, scalar)
    }

    /// (a+b√Δ)(c+d√Δ) 在同一局部根基上仍是有序对。
    pub fn mul(self, w: &mut Work<'_, '_, '_>, rhs: Self, delta: usize) -> Result<Self> {
        let ac = w.mul(self.a, rhs.a)?;
        let bd = w.mul(self.b, rhs.b)?;
        let product = w.mul(bd, delta)?;
        let ad = w.mul(self.a, rhs.b)?;
        let bc = w.mul(self.b, rhs.a)?;
        Ok(Self { a: w.add(ac, product)?, b: w.add(ad, bc)? })
    }

    /// 保留 Δ 的实值，即使它为零或平方根落回底域也能识别精确等号。
    pub fn square(self, w: &mut Work<'_, '_, '_>, delta: usize) -> Result<Self> {
        let aa = w.mul(self.a, self.a)?;
        let bb = w.mul(self.b, self.b)?;
        let bbd = w.mul(bb, delta)?;
        let ab = w.mul(self.a, self.b)?;
        Ok(Self { a: w.add(aa, bbd)?, b: w.add(ab, ab)? })
    }

    pub fn sign(self, w: &mut Work<'_, '_, '_>, delta: usize) -> Result<Ordering> {
        w.sign_expression(RadicalExpression {
            constant: self.a, weight: self.b, radicand: delta,
        })
    }
}
