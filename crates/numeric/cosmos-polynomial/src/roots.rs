//! 低次不可约因子到有理或实二次分支的精确转换。

use crate::{
    Polynomial, Workspace, dense::{input, positive_word, zero}, square_free::invariant,
};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_numeric::{FieldArithmetic, IntegerSign, QuadraticBranch, RationalRef, field_integer};

/// 一个实际有理根或 a±√b 的实二次根。二次候选有正非平方 b 和明确分支。
pub struct RootCandidate<'a> {
    pub center: RationalRef<'a, 'a>,
    pub radicand: Option<RationalRef<'a, 'a>>,
    pub branch: Option<QuadraticBranch>,
}

/// 成功计算的有限实根集合。每项占两个槽，根内数符号在内部记录分支。
/// 次数覆盖与坐标几何绑定由调用侧验证。
pub struct Roots<'a> {
    pub(crate) values: Polynomial<'a>,
    pub(crate) count: usize,
}

impl Roots<'_> {
    /// 候选数。候选顺序取决于因子枚举和分支。
    pub fn len(&self) -> usize { self.count }

    /// 检查有限候选集是否为空。
    pub fn is_empty(&self) -> bool { self.count == 0 }

    /// O(1) 借出一个实际根，越界拒绝。分量和候选的寿命与输出存储一致。
    pub fn get(&self, index: usize, cancel: CancellationToken<'_>) -> Result<RootCandidate<'_>> {
        crate::dense::observe(cancel)?;
        if index >= self.count {
            return Err(Error::new(ErrorCode::ResultIndexOutOfRange));
        }
        let center = self.values.coefficient(2 * index, cancel)?;
        let delta = self.values.coefficient(2 * index + 1, cancel)?;
        let (radicand, branch) = match delta.numerator().sign() {
            IntegerSign::Zero => (None, None),
            IntegerSign::Positive => (Some(delta), Some(QuadraticBranch::Positive)),
            IntegerSign::Negative => (Some(delta.into_negated()), Some(QuadraticBranch::Negative)),
        };
        Ok(RootCandidate { center, radicand, branch })
    }

    fn push(
        &mut self, center: &RationalRef<'_, '_>, signed_delta: &RationalRef<'_, '_>, cancel: CancellationToken<'_>,
    ) -> Result<()> {
        let offset = self.count.checked_mul(2).ok_or_else(invariant)?;
        self.values.set(offset, center, cancel)?;
        self.values.set(offset + 1, signed_delta, cancel)?;
        self.count += 1;
        Ok(())
    }

    /// 把首一一次／二次因子除回 λ>0 的原坐标。一般重组只接受不可约二次。
    /// 直接低次路径同时展开平方判别式，重根只交付一次。
    pub(crate) fn append(
        &mut self, factor: &Polynomial<'_>, scale: &RationalRef<'_, '_>,
        skip_reducible: bool, ws: &mut Workspace<'_, '_>,
    ) -> Result<()> {
        let cancel = ws.cancel;
        let n = factor.len(cancel)?;
        let z = field_integer(IntegerSign::Zero, &[], cancel)?;
        let [a, b, tmp, div, root, result] = &mut ws.storage.slots;
        let mut ops = FieldArithmetic { workspace: &mut ws.storage.arithmetic, cancel };
        match n {
            1 => Ok(()),
            2 => {
                let c = factor.coefficient(0, cancel)?.into_negated();
                let center = ops.div(&c, scale, tmp.reborrow())?;
                self.push(&center, &z, cancel)
            }
            3 => {
                let two = positive_word(&[2], cancel)?;
                let four = positive_word(&[4], cancel)?;
                let linear = factor.coefficient(1, cancel)?;
                let constant = factor.coefficient(0, cancel)?;
                let sum = ops.mul(&linear, &linear, a.reborrow())?;
                let product = ops.mul(&four, &constant, b.reborrow())?;
                let delta = ops.sub(&sum, &product, tmp.reborrow())?;
                if matches!(delta.numerator().sign(), IntegerSign::Negative) {
                    return Ok(());
                }
                let denominator = ops.mul(&two, scale, div.reborrow())?;
                let center = ops.div(&linear.into_negated(), &denominator, a.reborrow())?;
                if zero(&delta) {
                    return if skip_reducible { Ok(()) } else { self.push(&center, &z, cancel) };
                }
                let denominator = ops.mul(&denominator, &denominator, b.reborrow())?;
                let radicand = ops.div(&delta, &denominator, result.reborrow())?;
                match ops.sqrt(&radicand, root.reborrow())? {
                    Some(_) if skip_reducible => Ok(()),
                    Some(root) => {
                        let lower = ops.sub(&center, &root, tmp.reborrow())?;
                        self.push(&lower, &z, cancel)?;
                        let upper = ops.add(&center, &root, tmp.reborrow())?;
                        self.push(&upper, &z, cancel)
                    }
                    None => {
                        self.push(&center, &radicand.negated(cancel)?, cancel)?;
                        self.push(&center, &radicand, cancel)
                    }
                }
            }
            _ => Err(input()),
        }
    }
}
