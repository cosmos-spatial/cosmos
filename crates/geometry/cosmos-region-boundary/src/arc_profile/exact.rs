//! 单图内二次实根的精确判号。系数可带底根，分母只按真实正负规范化。

use super::{Form, Root};
use crate::segment_profile::Leaf;
use core::cmp::Ordering::{self, Equal, Greater, Less};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_numeric::{RadicalExpression, RadicalWorkspace};

// 交叉乘后按底根实权的绝对和小于 2^144。两层外根及两底根依次消去，
// 144×16=2304 位。乘加预检按两个操作数计，160×32 位覆盖 2×2304+2。
// 每根展开至多 9 行，差和权重至多 6 行，外根比较至多 17 行。
const WIDTH: usize = 160;
const ROWS: usize = 64;

/// 只返回三个实数的符号，不判定几何有效性或根数。
pub struct Signs {
    pub lead: Ordering,
    pub constant: Ordering,
    pub discriminant: Ordering,
}

/// 独占借用已计量的数值区。每个判号重新建表，行号不跨调用。
pub struct Exact<'a, 'c> {
    words: &'a mut [u32],
    pub(super) cancel: CancellationToken<'c>,
}

impl<'a, 'c> Exact<'a, 'c> {
    pub fn words() -> Result<usize> { RadicalWorkspace::words(ROWS, 2, WIDTH) }

    pub fn new(words: &'a mut [u32], cancel: CancellationToken<'c>) -> Self {
        Self { words, cancel }
    }

    /// @brief 精确计算 A、C 和 b²−AC 的符号，包含首项消失和负判别式。
    /// @pre 正底根、整纳米输入导出的系数。固定上界，取消与容量错误原样返回。
    pub fn signs(&mut self, form: Form) -> Result<Signs> {
        let cancel = self.cancel;
        self.evaluate(form, form, |w, [mask, _]| {
            let q = coefficients(w, form, mask, cancel)?;
            Ok(Signs {
                lead: w.sign(q.a)?, constant: w.sign(q.c)?,
                discriminant: w.sign(q.delta)?,
            })
        })
    }

    /// @brief 按实值比较一次或二次根。允许不同底根、相关根和重根。
    /// @pre 每个输入是已核对次数和分支的实根，或正分母的 u64 比值。
    /// @post 不以形式共轭作除法，不在数值失败时推断次序。
    /// @complexity 最多两底根、两外根，时间与字区均为固定上界，无共享写入。
    pub fn compare(&mut self, x: Root, y: Root) -> Result<Ordering> {
        if x == y { return Ok(Equal); }
        let cancel = self.cancel;
        self.evaluate(x.form, y.form, |w, [i, j]| {
            let zero = w.integer(0)?;
            let p = expand(w, x, i, zero, cancel)?;
            let q = expand(w, y, j, zero, cancel)?;
            let left = w.mul(p.n, q.d)?;
            let right = w.mul(q.n, p.d)?;
            let constant = w.sub(left, right)?;
            let weight = signed(w, q.d, x.branch, zero)?;
            let last = signed(w, p.d, -i32::from(y.branch), zero)?;
            let first = RadicalExpression { constant, weight, radicand: p.delta };
            w.sign_two_roots(first, last, q.delta)
        })
    }

    fn evaluate<T>(
        &mut self, x: Form, y: Form,
        op: impl FnOnce(&mut RadicalWorkspace<'_, '_, '_>, [usize; 2]) -> Result<T>,
    ) -> Result<T> {
        self.evaluate_with(x,y,ROWS,WIDTH,op)
    }

    pub(super) fn evaluate_with<T>(
        &mut self, x: Form, y: Form, rows: usize, width: usize,
        op: impl FnOnce(&mut RadicalWorkspace<'_, '_, '_>, [usize; 2]) -> Result<T>,
    ) -> Result<T> {
        let mut bases = [1; 2];
        let mut count = 0;
        let mut masks = [0; 2];
        for (i, f) in [x, y].into_iter().enumerate() {
            if f.h == 0 { continue; }
            if f.r <= 0 { return Err(invalid()); }
            if count == 0 || bases[0] != f.r {
                bases[count] = f.r;
                count += 1;
            }
            masks[i] = if f.r == bases[0] { 1 } else { 2 };
        }
        let leaves = bases.map(Leaf::new);
        let refs = [&leaves[0].value(self.cancel)?, &leaves[1].value(self.cancel)?];
        let mut w = RadicalWorkspace::new(self.words, rows, &refs[..count], width, self.cancel)?;
        op(&mut w, masks)
    }
}

struct Coefficients { a: usize, b: usize, c: usize, delta: usize }
pub(crate) struct Fraction {
    pub(crate) n: usize,
    pub(crate) d: usize,
    pub(crate) delta: usize,
}

fn coefficients(
    w: &mut RadicalWorkspace<'_, '_, '_>, f: Form, mask: usize, cancel: CancellationToken<'_>,
) -> Result<Coefficients> {
    let [a, b, c, h] = [f.a, f.b, f.c, f.h].map(Leaf::new);
    let h = h.value(cancel)?;
    let mut row = |v: &Leaf| {
        let value = v.value(cancel)?;
        if mask == 0 { w.row(&[(0, &value)]) } else { w.row(&[(0, &value), (mask, &h)]) }
    };
    let a = row(&a)?;
    let c = row(&c)?;
    let b = w.row(&[(0, &b.value(cancel)?)])?;
    let ac = w.mul(a, c)?;
    let bb = w.mul(b, b)?;
    Ok(Coefficients { a, b, c, delta: w.sub(bb, ac)? })
}

// 分母取 |A|，根次序便不依赖 A 的符号。A 恰为零时按一次式直接处理。
pub(crate) fn expand(
    w: &mut RadicalWorkspace<'_, '_, '_>, root: Root, mask: usize, zero: usize,
    cancel: CancellationToken<'_>,
) -> Result<Fraction> {
    let Coefficients { a, b, c, delta } = coefficients(w, root.form, mask, cancel)?;
    match (w.sign(a)?, root.branch) {
        (Equal, 0) if root.form.b != 0 => {
            let twice = w.add(b, b)?;
            let (n, d) = if root.form.b > 0 { (w.sub(zero, c)?, twice) }
                else { (c, w.sub(zero, twice)?) };
            Ok(Fraction { n, d, delta: zero })
        }
        (Greater, -1 | 1) => Ok(Fraction { n: w.sub(zero, b)?, d: a, delta }),
        (Less, -1 | 1) => Ok(Fraction { n: b, d: w.sub(zero, a)?, delta }),
        _ => Err(invalid()),
    }
}

pub(super) fn signed(
    w: &mut RadicalWorkspace<'_, '_, '_>, row: usize, sign: impl Into<i32>, zero: usize,
) -> Result<usize> {
    match sign.into() {
        -1 => w.sub(zero, row),
        0 => Ok(zero),
        1 => Ok(row),
        _ => Err(invalid()),
    }
}

fn invalid() -> Error { Error::new(ErrorCode::ContractMismatch) }
