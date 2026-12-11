//! 素数域的一次与不可约二次种子。

use crate::{dense::observe, prime::Prime};
use cosmos_foundation::{CancellationToken, Result};

#[derive(Clone, Copy)]
pub(crate) struct Seed {
    pub(crate) c: u32,
    pub(crate) b: u32,
    pub(crate) degree: usize,
}

impl Seed {
    pub(crate) fn shift(self, x: [u32; 2], p: Prime) -> [u32; 2] {
        if self.degree == 1 {
            [p.sub(0, p.mul(self.c, x[0])), 0]
        } else {
            [p.sub(0, p.mul(self.c, x[1])), p.sub(x[0], p.mul(self.b, x[1]))]
        }
    }

    pub(crate) fn eval(self, q: &[u32], p: Prime, cancel: CancellationToken<'_>) -> Result<[u32; 2]> {
        let mut r = [0, 0];
        for &a in q.iter().rev() {
            observe(cancel)?;
            r = self.shift(r, p);
            r[0] = p.add(r[0], a);
        }
        Ok(r)
    }

    pub(crate) fn irreducible(self, p: Prime) -> bool {
        if self.degree == 1 {
            return true;
        }
        if p.0 == 2 {
            return self.c == 1 && self.b == 1;
        }
        let square = p.mul(self.b, self.b);
        let delta = p.sub(square, p.mul(4 % p.0, self.c));
        delta != 0 && p.pow(delta, (p.0 - 1) / 2) == p.0 - 1
    }

    pub(crate) fn mul(self, x: [u32; 2], y: [u32; 2], p: Prime) -> [u32; 2] {
        let a0 = p.mul(x[0], y[0]);
        if self.degree == 1 {
            return [a0, 0];
        }
        let a1 = p.add(p.mul(x[0], y[1]), p.mul(x[1], y[0]));
        let a2 = p.mul(x[1], y[1]);
        let [c, b] = self.shift([a1, a2], p);
        [p.add(c, a0), b]
    }

    /// q₀⁻¹ = f₀' / Q' mod f₀，由 (f₀q₀)' = f₀'q₀ + f₀q₀'。
    pub(crate) fn cofactor_inverse(self, derivative: &[u32], p: Prime, cancel: CancellationToken<'_>) -> Result<[u32; 2]> {
        let [u, v] = self.eval(derivative, p, cancel)?;
        if self.degree == 1 {
            return Ok([p.inverse(u)?, 0]);
        }
        // 乘以 u+vX 的矩阵行列式为 u(u−vb)+v²c。
        let conjugate = p.sub(u, p.mul(v, self.b));
        let det = p.add(p.mul(u, conjugate), p.mul(self.c, p.mul(v, v)));
        let inv = p.inverse(det)?;
        let inverse = [p.mul(conjugate, inv), p.sub(0, p.mul(v, inv))];
        Ok(self.mul([self.b, 2 % p.0], inverse, p))
    }
}

/// 穷尽小素数的首一一次和不可约二次，按次数分组。
/// 约化平方自由且全次数已找到时可以提前完成，穷尽复杂度 O(p²deg(Q))。
pub(crate) fn enumerate(
    q: &[u32], p: Prime, cancel: CancellationToken<'_>, mut found: impl FnMut(Seed) -> Result<()>,
) -> Result<(usize, usize)> {
    let degree = q.len() - 1;
    let mut linear = 0;
    for c in 0..p.0 {
        let seed = Seed { c, b: 0, degree: 1 };
        if seed.eval(q, p, cancel)? == [0, 0] {
            found(seed)?;
            linear += 1;
            if linear == degree {
                return Ok((linear, 0));
            }
        }
    }
    let mut quadratic = 0;
    if degree - linear >= 2 {
        for b in 0..p.0 {
            for c in 0..p.0 {
                observe(cancel)?;
                let seed = Seed { c, b, degree: 2 };
                if seed.irreducible(p) && seed.eval(q, p, cancel)? == [0, 0] {
                    found(seed)?;
                    quadratic += 1;
                    if degree - linear - 2 * quadratic < 2 {
                        return Ok((linear, quadratic));
                    }
                }
            }
        }
    }
    Ok((linear, quadratic))
}
