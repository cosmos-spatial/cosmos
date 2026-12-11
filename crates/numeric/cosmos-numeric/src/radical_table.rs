//! 至多三变量的有限根式商代数，系数仍为规范有理数。

use crate::{
    FieldArithmetic, FieldCell, FieldStorage, IntegerSign, RationalRef, RationalSlot,
    common::observe, field_integer, multiradical_sign, rational::accumulator::Accumulator,
};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use core::cmp::Ordering;

/// 以掩码表示单项式的有限系数表。所有参与同一运算的表须使用同序根基。
/// 表只表示形式约化系数，真实值相等由正根求值裁决。
pub struct RadicalTable<'a> {
    coefficients: [FieldCell<'a>; 8],
    width: usize,
}

impl<'a> RadicalTable<'a> {
    /// 独占借用每项幅值，初始为零，根数不超过三。未使用的高位槽不访问。
    pub fn new(slots: [RationalSlot<'a>; 8], root_count: usize) -> Result<Self> {
        if root_count > 3 {
            return Err(input());
        }
        Ok(Self {
            coefficients: slots.map(FieldCell::new),
            width: 1 << root_count,
        })
    }

    /// 设置一个有效掩码的规范系数，短槽、取消沿有理前缀合同传播。
    pub fn set(
        &mut self,
        index: usize,
        value: &RationalRef<'_, '_>,
        cancel: CancellationToken<'_>,
    ) -> Result<()> {
        self.coefficients[..self.width]
            .get_mut(index)
            .ok_or_else(input)?
            .assign(value, cancel)
    }

    /// 只读借出一个有效掩码的规范系数，未赋值为零。时间 O(1)。
    pub fn coefficient(
        &self,
        index: usize,
        cancel: CancellationToken<'_>,
    ) -> Result<RationalRef<'_, '_>> {
        self.coefficients[..self.width]
            .get(index)
            .ok_or_else(input)?
            .value(cancel)
    }

    /// 等宽表的规范系数复制，只触及有效项。
    pub fn copy_from(
        &mut self,
        source: &RadicalTable<'_>,
        cancel: CancellationToken<'_>,
    ) -> Result<()> {
        observe(cancel)?;
        self.check_width(source)?;
        for i in 0..self.width {
            self.set(i, &source.coefficient(i, cancel)?, cancel)?;
        }
        Ok(())
    }

    /// 逐项精确加减，临时槽顺序复用。分支 subtract 为真时计算 left−right。
    /// L 为实际最大分量位长，k≤3。保守 O(2^k L³) 位时间和 O(L) 独占暂存。
    pub fn sum(
        &mut self,
        left: &RadicalTable<'_>,
        right: &RadicalTable<'_>,
        subtract: bool,
        tmp: &mut RationalSlot<'_>,
        ops: &mut FieldArithmetic<'_, '_, '_>,
    ) -> Result<()> {
        observe(ops.cancel)?;
        self.check_width(left)?;
        self.check_width(right)?;
        for i in 0..self.width {
            let x = left.coefficient(i, ops.cancel)?;
            let y = right.coefficient(i, ops.cancel)?;
            let result = if subtract {
                ops.sub(&x, &y, tmp.reborrow())?
            } else {
                ops.add(&x, &y, tmp.reborrow())?
            };
            self.set(i, &result, ops.cancel)?;
        }
        Ok(())
    }

    /// 精确除各项以非零有理数，保持原根基。只借一个顺序复用槽。
    pub fn divide_by_rational(
        &mut self,
        d: &RationalRef<'_, '_>,
        tmp: &mut RationalSlot<'_>,
        ops: &mut FieldArithmetic<'_, '_, '_>,
    ) -> Result<()> {
        observe(ops.cancel)?;
        if zero(d) {
            return Err(input());
        }
        if d.numerator().magnitude().limbs() == [1]
            && d.denominator().limbs() == [1]
            && matches!(d.numerator().sign(), IntegerSign::Positive)
        {
            return Ok(());
        }
        for i in 0..self.width {
            let value = self.coefficient(i, ops.cancel)?;
            if zero(&value) {
                continue;
            }
            let quotient = ops.div(&value, d, tmp.reborrow())?;
            self.set(i, &quotient, ops.cancel)?;
        }
        Ok(())
    }

    /// 精确约化两个表的乘积。每个掩码的根重复项乘对应正有理根内数。
    pub fn product(
        &mut self,
        left: &RadicalTable<'_>,
        right: &RadicalTable<'_>,
        roots: &[&RationalRef<'_, '_>],
        scratch: &mut [RationalSlot<'_>; 6],
        ops: &mut FieldArithmetic<'_, '_, '_>,
    ) -> Result<()> {
        self.products(
            [(left, right), (left, right)],
            1,
            false,
            roots,
            scratch,
            ops,
        )
    }

    /// 在同一输出中累积两个乘积，供具名复数乘法及点积/叉积使用。
    /// k 为根数，m=2^k，L 覆盖实际操作数。最多 O(m²) 对项，保守 O(m² L³) 位时间。
    /// 两槽保持部分和、一槽保持乘积、三槽复用乘重复根因子，不创建稠密乘积副本。
    pub fn pair_products(
        &mut self,
        pairs: [(&RadicalTable<'_>, &RadicalTable<'_>); 2],
        subtract: bool,
        roots: &[&RationalRef<'_, '_>],
        scratch: &mut [RationalSlot<'_>; 6],
        ops: &mut FieldArithmetic<'_, '_, '_>,
    ) -> Result<()> {
        self.products(pairs, 2, subtract, roots, scratch, ops)
    }

    /// 真实正根求值。根相关时允许形式非零而实值为零。
    pub fn sign(
        &self,
        roots: &[&RationalRef<'_, '_>],
        storage: &mut FieldStorage<'_, 13>,
        cancel: CancellationToken<'_>,
    ) -> Result<Ordering> {
        self.check_roots(roots, cancel)?;
        let zero = field_integer(IntegerSign::Zero, &[], cancel)?;
        let mut values: [_; 8] = core::array::from_fn(|_| None);
        for (i, value) in values.iter_mut().take(self.width).enumerate() {
            *value = Some(self.coefficient(i, cancel)?);
        }
        let refs = values.each_ref().map(|v| v.as_ref().unwrap_or(&zero));
        multiradical_sign(roots, &refs[..self.width], storage, cancel)
    }

    fn check_width(&self, other: &RadicalTable<'_>) -> Result<()> {
        if self.width != other.width {
            return Err(input());
        }
        Ok(())
    }

    fn check_roots(
        &self,
        roots: &[&RationalRef<'_, '_>],
        cancel: CancellationToken<'_>,
    ) -> Result<()> {
        observe(cancel)?;
        if roots.len() > 3
            || self.width != 1 << roots.len()
            || roots
                .iter()
                .any(|r| !matches!(r.numerator().sign(), IntegerSign::Positive))
        {
            return Err(input());
        }
        Ok(())
    }

    fn products(
        &mut self,
        pairs: [(&RadicalTable<'_>, &RadicalTable<'_>); 2],
        count: usize,
        subtract: bool,
        roots: &[&RationalRef<'_, '_>],
        [a, b, product, x, y, z]: &mut [RationalSlot<'_>; 6],
        ops: &mut FieldArithmetic<'_, '_, '_>,
    ) -> Result<()> {
        self.check_roots(roots, ops.cancel)?;
        for (left, right) in &pairs[..count] {
            self.check_width(left)?;
            self.check_width(right)?;
        }
        for mask in 0..self.width {
            let mut sum = Accumulator::new([a.reborrow(), b.reborrow()]);
            for (n, (left, right)) in pairs[..count].iter().enumerate() {
                for i in 0..self.width {
                    let j = i ^ mask;
                    let u = left.coefficient(i, ops.cancel)?;
                    if zero(&u) {
                        continue;
                    }
                    let v = right.coefficient(j, ops.cancel)?;
                    if zero(&v) {
                        continue;
                    }
                    let mut term = ops.mul(&u, &v, product.reborrow())?;
                    for (axis, (root, slot)) in
                        roots.iter().zip([&mut *x, &mut *y, &mut *z]).enumerate()
                    {
                        if i & j & (1 << axis) != 0 {
                            term = ops.mul(&term, root, slot.reborrow())?;
                        }
                    }
                    if n == 1 && subtract {
                        term = term.into_negated();
                    }
                    sum.add(&term, ops)?;
                }
            }
            self.set(mask, &sum.value(ops.cancel)?, ops.cancel)?;
        }
        Ok(())
    }
}

fn zero(value: &RationalRef<'_, '_>) -> bool {
    matches!(value.numerator().sign(), IntegerSign::Zero)
}
fn input() -> Error {
    Error::new(ErrorCode::ContractMismatch)
}
