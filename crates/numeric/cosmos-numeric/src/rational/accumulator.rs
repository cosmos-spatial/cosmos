//! 交替槽中的规范有理和，只由本次运算产生的有效前缀恢复数值。

use super::RationalRef;
use crate::{
    FieldArithmetic, IntegerSign, RationalSlot, field_integer, integer_from_parts,
    natural_from_canonical_limbs,
};
use cosmos_foundation::{CancellationToken, Result};

pub(crate) struct Accumulator<'a> {
    current: RationalSlot<'a>,
    next: RationalSlot<'a>,
    // None 表示尚无已提交的部分和，不读当前槽。
    active: Option<(IntegerSign, usize, usize)>,
}

impl<'a> Accumulator<'a> {
    pub(crate) fn new([current, next]: [RationalSlot<'a>; 2]) -> Self {
        Self {
            current,
            next,
            active: None,
        }
    }

    pub(crate) fn add(
        &mut self,
        term: &RationalRef<'_, '_>,
        ops: &mut FieldArithmetic<'_, '_, '_>,
    ) -> Result<()> {
        let value = read(self.active, &self.current, ops.cancel)?;
        let sum = ops.add(&value, term, self.next.reborrow())?;
        self.active = Some(prefix(&sum));
        core::mem::swap(&mut self.current, &mut self.next);
        Ok(())
    }

    pub(crate) fn value(&self, cancel: CancellationToken<'_>) -> Result<RationalRef<'_, '_>> {
        read(self.active, &self.current, cancel)
    }
}

pub(super) fn prefix(value: &RationalRef<'_, '_>) -> (IntegerSign, usize, usize) {
    (
        value.numerator().sign(),
        value.numerator().magnitude().limbs().len(),
        value.denominator().limbs().len(),
    )
}

// 两个调用者只保存已成功写入对应槽的规范输出前缀，且移动槽时同步移动描述。
pub(super) fn read<'a>(
    active: Option<(IntegerSign, usize, usize)>,
    slot: &'a RationalSlot<'_>,
    cancel: CancellationToken<'_>,
) -> Result<RationalRef<'a, 'a>> {
    let Some((sign, n, d)) = active else {
        return field_integer(IntegerSign::Zero, &[], cancel);
    };
    let numerator = integer_from_parts(
        sign,
        natural_from_canonical_limbs(&slot.numerator[..n], cancel)?,
        cancel,
    )?;
    let denominator = natural_from_canonical_limbs(&slot.denominator[..d], cancel)?;
    Ok(RationalRef {
        numerator,
        denominator,
    })
}
