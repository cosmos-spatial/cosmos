use cosmos_foundation::Result;
use core::cmp::Ordering::Greater;

use crate::IntegerSign;
use super::{DyadicContext, DyadicInterval, context::{capacity, invariant}, integer::Value};

impl<'l> DyadicContext<'l, '_> {
    /// @brief 包围 [0,1/2] 自变量的反正切真值。
    /// @pre 两端为同格非负值且上端至多 1/2，工作小数位数至少为 2。
    /// @post 交错首遗漏项按其符号给出单侧余项。每次算术均保留向外舍入。
    /// @complexity p 为工作小数位数，有 O(p) 项，保留常数个 O(p) 位幅值。
    /// 以逐字乘及单字除估算为 O(p³) 位操作，极高精度项分母变宽后仍由同一上界覆盖。
    /// @note arctan 的交错幂级数见 NIST DLMF 4.24.3。x²≤1/4，幂的上界递推
    /// U'≤ceil(U/4)，直到至多两格；随即用其上界包住首遗漏项，避免尾项停在一格。
    /// @thread_safety 幅值与账目属于当前调用，每轮和实际幅值操作均观察取消。
    pub fn atan_small(&self, x: &DyadicInterval<'l>) -> Result<DyadicInterval<'l>> {
        self.observe()?;
        if self.bits < 2 || x.bits != self.bits || x.lo.negative
            || x.hi.cmp(&self.power_of_two(self.bits - 1)?, self)? == Greater
        {
            return Err(invariant());
        }
        let squared = self.square(x)?;
        let mut power = self.copy(x)?;
        let mut sum = self.copy(x)?;
        let mut subtract = true;
        let mut denominator = 3u64;
        loop {
            let next = self.mul(&power, &squared)?;
            if matches!(next.hi.limbs(), [] | [1 | 2]) {
                let remainder = self.range(Value::zero(), next.hi);
                return if subtract { self.sub(&sum, &remainder) } else { self.add(&sum, &remainder) };
            }
            let term = self.divide_integer(&next, denominator)?;
            sum = if subtract { self.sub(&sum, &term)? } else { self.add(&sum, &term)? };
            power = next;
            subtract = !subtract;
            denominator = denominator.checked_add(2).ok_or_else(capacity)?;
        }
    }

    fn divide_integer(&self, x: &DyadicInterval<'l>, d: u64) -> Result<DyadicInterval<'l>> {
        let words = [d as u32, (d >> 32) as u32];
        let size = (64 - d.leading_zeros()).div_ceil(32) as usize;
        let d = &words[..size];
        let (lo, _) = self.quotient(x.lo.limbs(), d, 0)?;
        let (hi, inexact) = self.quotient(x.hi.limbs(), d, 0)?;
        Ok(self.range(lo, self.directed(hi, inexact, false, true)?))
    }

    /// Machin 恒等式给出 π=16 atan(1/5)−4 atan(1/239)。
    /// 两有理自变量均在快速收敛域内。返回当前精度的有向界，可供同一求值轮次共用。
    pub fn pi(&self) -> Result<DyadicInterval<'l>> {
        let a = self.atan_small(&self.ratio(IntegerSign::Positive, &[1], &[5])?)?;
        let b = self.atan_small(&self.ratio(IntegerSign::Positive, &[1], &[239])?)?;
        self.sub(&self.scale_unsigned(&a, 16)?, &self.scale_unsigned(&b, 4)?)
    }
}
