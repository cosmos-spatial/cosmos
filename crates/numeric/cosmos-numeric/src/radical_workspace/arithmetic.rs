use super::RadicalWorkspace;
use crate::{FieldArithmetic, IntegerSign, rational::accumulator::Accumulator};
use cosmos_foundation::{Error, ErrorCode, Result};

impl RadicalWorkspace<'_, '_, '_> {
    /// @brief 同根基表达式逐项精确相加。
    pub fn add(&mut self, x: usize, y: usize) -> Result<usize> {
        self.combine(x, y, false)
    }

    /// @brief 同根基表达式逐项精确相减。
    pub fn sub(&mut self, x: usize, y: usize) -> Result<usize> {
        self.combine(x, y, true)
    }

    fn combine(&mut self, x: usize, y: usize, subtract: bool) -> Result<usize> {
        self.require_row(x)?;
        self.require_row(y)?;
        let out = self.reserve()?;
        let width = self.width();
        let [slot, ..] = &mut self.storage.slots;
        let mut ops = FieldArithmetic { workspace: &mut self.storage.arithmetic, cancel: self.cancel };
        for mask in 0..width {
            let a = self.table.get(x + mask, self.cancel)?;
            let b = self.table.get(y + mask, self.cancel)?;
            let c = if subtract {
                ops.sub(&a, &b, slot.reborrow())?
            } else {
                ops.add(&a, &b, slot.reborrow())?
            };
            self.table.set(out + mask, &c, self.cancel)?;
        }
        Ok(out)
    }

    /// @brief 同根基表达式相乘，重复出现的根变量直接约化为其有理根内数。
    /// @complexity m=2^k 为系数个数，L 为实际有理分量位长。最多 m² 对项，
    /// 保守 O(m²L³) 位时间，幅值工作区独占并顺序复用。
    pub fn mul(&mut self, x: usize, y: usize) -> Result<usize> {
        self.require_row(x)?;
        self.require_row(y)?;
        let out = self.reserve()?;
        let width = self.width();
        let [a, b, product, r0, r1, r2, r3, ..] = &mut self.storage.slots;
        let mut ops = FieldArithmetic { workspace: &mut self.storage.arithmetic, cancel: self.cancel };
        for mask in 0..width {
            let mut sum = Accumulator::new([a.reborrow(), b.reborrow()]);
            for i in 0..width {
                let left = self.table.get(x + i, self.cancel)?;
                if matches!(left.numerator().sign(), IntegerSign::Zero) {
                    continue;
                }
                let j = i ^ mask;
                let right = self.table.get(y + j, self.cancel)?;
                if matches!(right.numerator().sign(), IntegerSign::Zero) {
                    continue;
                }
                let mut term = ops.mul(&left, &right, product.reborrow())?;
                let repeated = [&mut *r0, &mut *r1, &mut *r2, &mut *r3];
                for (axis, (root, slot)) in self.roots.iter().zip(repeated).enumerate() {
                    if i & j & (1 << axis) != 0 {
                        term = ops.mul(&term, root, slot.reborrow())?;
                    }
                }
                sum.add(&term, &mut ops)?;
            }
            self.table.set(out + mask, &sum.value(self.cancel)?, self.cancel)?;
        }
        Ok(out)
    }

    /// @brief 精确除以只含非零有理常数项的行。根基和实分支保持。
    pub fn div_rational(&mut self, x: usize, y: usize) -> Result<usize> {
        self.require_row(x)?;
        self.require_row(y)?;
        let width = self.width();
        for mask in 1..width {
            if !matches!(self.table.get(y + mask, self.cancel)?.numerator().sign(), IntegerSign::Zero) {
                return Err(Error::new(ErrorCode::ContractMismatch));
            }
        }
        let out = self.reserve()?;
        let [slot, ..] = &mut self.storage.slots;
        let mut ops = FieldArithmetic { workspace: &mut self.storage.arithmetic, cancel: self.cancel };
        for mask in 0..width {
            let coefficient = self.table.get(x + mask, self.cancel)?;
            let denominator = self.table.get(y, self.cancel)?;
            let result = ops.div(&coefficient, &denominator, slot.reborrow())?;
            self.table.set(out + mask, &result, self.cancel)?;
        }
        Ok(out)
    }
}
