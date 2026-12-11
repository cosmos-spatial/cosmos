//! 有理矩形系数表上的逐系数恒等式。

use crate::{Polynomial, Workspace, arithmetic::product_len, dense::{input, short, zero}, workspace::table};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_numeric::FieldArithmetic;

/// x 次数为行内下标，z 次数为行号。矩形可以包含规范零系数。
pub struct Rectangle<'p, 'a> {
    coefficients: &'p Polynomial<'a>,
    x: usize,
    z: usize,
}

impl<'p, 'a> Rectangle<'p, 'a> {
    /// 核对矩形尺寸与完整有效输入。任一轴为空时统一为 (0,0)。无分配，O(1)。
    pub fn new(coefficients: &'p Polynomial<'a>, x: usize, z: usize, cancel: CancellationToken<'_>) -> Result<Self> {
        let (x, z) = if x == 0 || z == 0 { (0, 0) } else { (x, z) };
        if coefficients.len(cancel)? > x.checked_mul(z).ok_or_else(short)? {
            return Err(input());
        }
        Ok(Self { coefficients, x, z })
    }
}

/// 恒等式中的带符号乘积。subtract 置真时从常数表减去该项。
pub struct ProductTerm<'p, 'a> {
    pub left: Rectangle<'p, 'a>,
    pub right: Rectangle<'p, 'a>,
    pub subtract: bool,
}

/// 检查 P₀ + Σ(±AᵢBᵢ)=0 的全部有理系数。把一元表视为 z 宽度 1 的矩形。
/// 工作表按最大矩形扩展，O(Σ 左表槽数·右表槽数) 次有理原语，结果不借工作表。
/// 任何未完成项返回错误，不能产生相等结论。
pub fn check_identity(
    initial: Rectangle<'_, '_>, terms: &[ProductTerm<'_, '_>], mut scratch: &mut [u32], ws: &mut Workspace<'_, '_>,
) -> Result<bool> {
    let cancel = ws.cancel;
    let (mut x, mut z) = (initial.x, initial.z);
    for term in terms {
        crate::dense::observe(cancel)?;
        if term.left.x == 0 || term.right.x == 0 {
            continue;
        }
        x = x.max(product_len(term.left.x, term.right.x)?);
        z = z.max(product_len(term.left.z, term.right.z)?);
    }
    let mut result = table(&mut scratch, x.checked_mul(z).ok_or_else(short)?, ws)?;

    for row in 0..initial.z {
        crate::dense::observe(cancel)?;
        for column in 0..initial.x {
            let c = initial.coefficients.coefficient(row * initial.x + column, cancel)?;
            if !zero(&c) {
                result.set(row * x + column, &c, cancel)?;
            }
        }
    }
    let [product, sum, ..] = &mut ws.storage.slots;
    let mut ops = FieldArithmetic { workspace: &mut ws.storage.arithmetic, cancel };
    for t in terms {
        crate::dense::observe(cancel)?;
        if t.left.x == 0 || t.right.x == 0 {
            continue;
        }
        for row in 0..t.left.z {
            crate::dense::observe(cancel)?;
            for column in 0..t.left.x {
                let a = t.left.coefficients.coefficient(row * t.left.x + column, cancel)?;
                if zero(&a) {
                    continue;
                }
                for r in 0..t.right.z {
                    crate::dense::observe(cancel)?;
                    for c in 0..t.right.x {
                        let b = t.right.coefficients.coefficient(r * t.right.x + c, cancel)?;
                        if zero(&b) {
                            continue;
                        }
                        let i = (row + r) * x + column + c;
                        let p = ops.mul(&a, &b, product.reborrow())?;
                        let old = result.coefficient(i, cancel)?;
                        let value = if t.subtract { ops.sub(&old, &p, sum.reborrow())? } else { ops.add(&old, &p, sum.reborrow())? };
                        result.set(i, &value, cancel)?;
                    }
                }
            }
        }
    }
    result.is_zero(cancel)
}
