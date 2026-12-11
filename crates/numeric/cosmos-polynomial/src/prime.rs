//! 经确证的小素数系数及平方自由约化。

use crate::{Polynomial, dense::{observe, short}};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_numeric::{IntegerSign, RationalRef};

pub(crate) fn is_prime(p: u32, cancel: CancellationToken<'_>) -> Result<bool> {
    observe(cancel)?;
    if p < 2 {
        return Ok(false);
    }
    if p % 2 == 0 {
        return Ok(p == 2);
    }
    let mut q = 3;
    while q <= p / q {
        observe(cancel)?;
        if p % q == 0 {
            return Ok(false);
        }
        q += 2;
    }
    Ok(true)
}

#[derive(Clone, Copy)]
pub(crate) struct Prime(pub(crate) u32);

impl Prime {
    pub(crate) fn add(self, a: u32, b: u32) -> u32 {
        ((u64::from(a) + u64::from(b)) % u64::from(self.0)) as u32
    }

    pub(crate) fn sub(self, a: u32, b: u32) -> u32 {
        if a >= b { a - b } else { self.0 - (b - a) }
    }

    pub(crate) fn mul(self, a: u32, b: u32) -> u32 {
        ((u64::from(a) * u64::from(b)) % u64::from(self.0)) as u32
    }

    pub(crate) fn pow(self, mut a: u32, mut e: u32) -> u32 {
        let mut out = 1;
        while e != 0 {
            if e & 1 != 0 {
                out = self.mul(out, a);
            }
            a = self.mul(a, a);
            e >>= 1;
        }
        out
    }

    pub(crate) fn inverse(self, a: u32) -> Result<u32> {
        if a == 0 {
            return Err(crate::square_free::invariant());
        }
        Ok(self.pow(a, self.0 - 2))
    }

    pub(crate) fn index(self, i: usize) -> Result<u32> {
        Ok((u64::try_from(i).map_err(|_| short())? % u64::from(self.0)) as u32)
    }

    pub(crate) fn coeff(self, value: &RationalRef<'_, '_>, cancel: CancellationToken<'_>) -> Result<u32> {
        observe(cancel)?;
        if value.denominator().limbs() != [1] {
            return Err(crate::dense::input());
        }
        let mut r = 0u64;
        for words in value.numerator().magnitude().limbs().rchunks(256) {
            observe(cancel)?;
            for &word in words.iter().rev() {
                r = ((r << 32) | u64::from(word)) % u64::from(self.0);
            }
        }
        Ok(if matches!(value.numerator().sign(), IntegerSign::Negative) {
            self.sub(0, r as u32)
        } else {
            r as u32
        })
    }

    pub(crate) fn write(self, source: &Polynomial<'_>, out: &mut [u32], cancel: CancellationToken<'_>) -> Result<usize> {
        let n = source.len(cancel)?;
        let target = out.get_mut(..n).ok_or_else(short)?;
        for (i, a) in target.iter_mut().enumerate() {
            *a = self.coeff(&source.coefficient(i, cancel)?, cancel)?;
        }
        trim(target, cancel)
    }
}

pub(crate) fn trim(values: &[u32], cancel: CancellationToken<'_>) -> Result<usize> {
    for (i, &v) in values.iter().enumerate().rev() {
        if i & 255 == 0 {
            observe(cancel)?;
        }
        if v != 0 {
            return Ok(i + 1);
        }
    }
    Ok(0)
}

pub(crate) fn derivative(input: &[u32], out: &mut [u32], p: Prime, cancel: CancellationToken<'_>) -> Result<usize> {
    let out = out.get_mut(..input.len().saturating_sub(1)).ok_or_else(short)?;
    for (i, a) in out.iter_mut().enumerate() {
        observe(cancel)?;
        *a = p.mul(input[i + 1], p.index(i + 1)?);
    }
    trim(out, cancel)
}

pub(crate) fn narrow_rem(mut a: &mut [u32], b: &[u32], p: Prime, cancel: CancellationToken<'_>) -> Result<usize> {
    let lead = p.inverse(*b.last().ok_or_else(crate::dense::input)?)?;
    while a.len() >= b.len() {
        observe(cancel)?;
        let offset = a.len() - b.len();
        let scale = p.mul(a[a.len() - 1], lead);
        for (j, &v) in b.iter().enumerate() {
            if j & 255 == 0 {
                observe(cancel)?;
            }
            a[offset + j] = p.sub(a[offset + j], p.mul(scale, v));
        }
        let next = trim(&a[..a.len() - 1], cancel)?;
        a = &mut a[..next];
    }
    Ok(a.len())
}

pub(crate) fn coprime<'a>(mut a: &'a mut [u32], mut b: &'a mut [u32], p: Prime, cancel: CancellationToken<'_>) -> Result<bool> {
    while !b.is_empty() {
        let n = narrow_rem(a, b, p, cancel)?;
        a = &mut a[..n];
        core::mem::swap(&mut a, &mut b);
    }
    Ok(a.len() == 1)
}

/// 同时核对 Q、Q' 及 Q、K 的互素性。Q 首一保证任何真整首一公因子模 p 后仍保次。
pub(crate) fn good(
    q: &Polynomial<'_>, k: &Polynomial<'_>, p: Prime, a: &mut [u32], b: &mut [u32],
    cancel: CancellationToken<'_>,
) -> Result<bool> {
    let n = p.write(q, a, cancel)?;
    let m = derivative(&a[..n], b, p, cancel)?;
    if !coprime(&mut a[..n], &mut b[..m], p, cancel)? {
        return Ok(false);
    }
    let n = p.write(q, a, cancel)?;
    let m = p.write(k, b, cancel)?;
    coprime(&mut a[..n], &mut b[..m], p, cancel)
}

pub(crate) fn choose(
    q: &Polynomial<'_>, k: &Polynomial<'_>, limit: u32, a: &mut [u32], b: &mut [u32],
    cancel: CancellationToken<'_>,
) -> Result<Prime> {
    for p in 2..=limit {
        if is_prime(p, cancel)? && good(q, k, Prime(p), a, b, cancel)? {
            return Ok(Prime(p));
        }
    }
    Err(Error::new(ErrorCode::BudgetExceeded))
}
