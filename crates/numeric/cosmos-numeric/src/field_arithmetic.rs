//! 域运算逐步按实际操作数选择有理许可及独占前缀。

use crate::{
    IntegerSign, RationalOperationCapacity, RationalRef, RationalSlot, RationalWorkspace,
    add_rational, common::observe, div_rational, integer_from_parts, mul_rational,
    natural_from_canonical_limbs, radical_rebase_factor, rational_arithmetic_capacity,
    rational_sqrt_capacity, single_radical::sign_order, sqrt_rational, sub_rational,
};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use core::cmp::Ordering;

type Binary = for<'n, 'd> fn(
    &RationalRef<'_, '_>,
    &RationalRef<'_, '_>,
    &'n mut [u32],
    &'d mut [u32],
    RationalWorkspace<'_>,
    &RationalOperationCapacity,
    CancellationToken<'_>,
) -> Result<RationalRef<'n, 'd>>;

/// 共享八槽一次只供一个有理步骤，结果只借本步输出。无分配或隐藏状态。
pub struct FieldArithmetic<'w, 'a, 'c> {
    pub workspace: &'w mut RationalWorkspace<'a>,
    pub cancel: CancellationToken<'c>,
}

impl FieldArithmetic<'_, '_, '_> {
    fn binary<'o>(
        &mut self,
        op: Binary,
        x: &RationalRef<'_, '_>,
        y: &RationalRef<'_, '_>,
        out: RationalSlot<'o>,
    ) -> Result<RationalRef<'o, 'o>> {
        let cancel = self.cancel;
        observe(cancel)?;
        let capacity = rational_arithmetic_capacity(x, y)?;
        let work = self.checked(&out, &capacity)?;
        op(
            x,
            y,
            out.numerator,
            out.denominator,
            work,
            &capacity,
            cancel,
        )
    }

    /// 精确和。空根项等零值直接复制另一项，取消仍由复制入口观察。
    pub fn add<'o>(
        &mut self,
        x: &RationalRef<'_, '_>,
        y: &RationalRef<'_, '_>,
        out: RationalSlot<'o>,
    ) -> Result<RationalRef<'o, 'o>> {
        if sign(x) == Ordering::Equal {
            return y.copy_to(out, self.cancel);
        }
        if sign(y) == Ordering::Equal {
            return x.copy_to(out, self.cancel);
        }
        self.binary(add_rational, x, y, out)
    }

    /// 精确差，零项只需复制规范幅值。
    pub fn sub<'o>(
        &mut self,
        x: &RationalRef<'_, '_>,
        y: &RationalRef<'_, '_>,
        out: RationalSlot<'o>,
    ) -> Result<RationalRef<'o, 'o>> {
        if sign(y) == Ordering::Equal {
            return x.copy_to(out, self.cancel);
        }
        if sign(x) == Ordering::Equal {
            return y.negated(self.cancel)?.copy_to(out, self.cancel);
        }
        self.binary(sub_rational, x, y, out)
    }

    /// 精确积，零及单位系数无需实际乘法或 GCD。
    pub fn mul<'o>(
        &mut self,
        x: &RationalRef<'_, '_>,
        y: &RationalRef<'_, '_>,
        out: RationalSlot<'o>,
    ) -> Result<RationalRef<'o, 'o>> {
        for (factor, value) in [(x, y), (y, x)] {
            if sign(factor) == Ordering::Equal {
                return factor.copy_to(out, self.cancel);
            }
            if factor.denominator().limbs() == [1] && factor.numerator().magnitude().limbs() == [1]
            {
                return if sign(factor) == Ordering::Greater {
                    value.copy_to(out, self.cancel)
                } else {
                    value.negated(self.cancel)?.copy_to(out, self.cancel)
                };
            }
        }
        self.binary(mul_rational, x, y, out)
    }

    /// 精确商，调用者先保证除数非零。
    pub fn div<'o>(
        &mut self,
        x: &RationalRef<'_, '_>,
        y: &RationalRef<'_, '_>,
        out: RationalSlot<'o>,
    ) -> Result<RationalRef<'o, 'o>> {
        self.binary(div_rational, x, y, out)
    }

    /// 完全平方的规范非负有理根。非平方返回 None，资源及取消原传。
    pub fn sqrt<'o>(
        &mut self,
        x: &RationalRef<'_, '_>,
        out: RationalSlot<'o>,
    ) -> Result<Option<RationalRef<'o, 'o>>> {
        let cancel = self.cancel;
        observe(cancel)?;
        let capacity = rational_sqrt_capacity(x)?;
        let work = self.checked(&out, &capacity)?;
        sqrt_rational(x, out.numerator, out.denominator, work, &capacity, cancel)
    }

    /// 比值的准确正有理根。输入必须严格正；预检结果、比值及实际通用槽。
    pub fn rebase<'o>(
        &mut self,
        source: &RationalRef<'_, '_>,
        target: &RationalRef<'_, '_>,
        out: RationalSlot<'o>,
        ratio: RationalSlot<'_>,
    ) -> Result<Option<RationalRef<'o, 'o>>> {
        let cancel = self.cancel;
        observe(cancel)?;
        let capacity = rational_arithmetic_capacity(source, target)?;
        let work = self.checked(&out, &capacity)?;
        check_slot(&ratio, capacity.result_capacity().limb_capacity())?;
        radical_rebase_factor(
            source,
            target,
            out.numerator,
            out.denominator,
            ratio,
            work,
            &capacity,
            cancel,
        )
    }

    fn checked<'s>(
        &'s mut self,
        out: &RationalSlot<'_>,
        capacity: &RationalOperationCapacity,
    ) -> Result<RationalWorkspace<'s>> {
        check_slot(out, capacity.result_capacity().limb_capacity())?;
        let work = self.workspace.reborrow();
        let required = capacity.workspace_capacity().limb_capacity();
        for slot in [
            &*work.r0, &*work.r1, &*work.r2, &*work.r3, &*work.r4, &*work.r5, &*work.r6, &*work.r7,
        ] {
            if slot.len() < required {
                return Err(short());
            }
        }
        Ok(work)
    }
}

fn check_slot(out: &RationalSlot<'_>, required: usize) -> Result<()> {
    if out.numerator.len() < required || out.denominator.len() < required {
        return Err(short());
    }
    Ok(())
}

fn short() -> Error {
    Error::new(ErrorCode::RepresentationCapacityExceeded)
}

pub(crate) fn sign(value: &RationalRef<'_, '_>) -> Ordering {
    sign_order(value.numerator().sign())
}

/// 比较规范幅值身份，符号不同或长度不同时直接区分。依有效长度分段观察取消。
/// 时间 O(K) 字，K 为实际幅值总字数，O(1) 控制空间。
pub fn same_rational(
    x: &RationalRef<'_, '_>,
    y: &RationalRef<'_, '_>,
    cancel: CancellationToken<'_>,
) -> Result<bool> {
    observe(cancel)?;
    if sign(x) != sign(y) {
        return Ok(false);
    }
    for (a, b) in [
        (
            x.numerator().magnitude().limbs(),
            y.numerator().magnitude().limbs(),
        ),
        (x.denominator().limbs(), y.denominator().limbs()),
    ] {
        if a.len() != b.len() {
            return Ok(false);
        }
        for (first, second) in a.chunks(256).zip(b.chunks(256)) {
            observe(cancel)?;
            if first != second {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

/// 从静态单位分母及规范幅值构成短只读常量，不需要工作区。
pub fn field_integer<'a>(
    sign: IntegerSign,
    magnitude: &'a [u32],
    cancel: CancellationToken<'_>,
) -> Result<RationalRef<'a, 'static>> {
    let magnitude = natural_from_canonical_limbs(magnitude, cancel)?;
    RationalRef::from_unit_denominator(
        integer_from_parts(sign, magnitude, cancel)?,
        natural_from_canonical_limbs(&[1], cancel)?,
        cancel,
    )
}
