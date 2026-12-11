use super::parameter::{RationalSimilarity, invalid, zero};
pub use crate::{ExactCircle as CircleImage, ExactLine as LineImage};
use crate::{
    RationalCircleInput, RationalLineInput, carrier_values::normalize_line,
    overlap_preflight::observe,
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_numeric::{FieldArithmetic, FieldStorage, IntegerSign, RationalSlot};

impl RationalSimilarity<'_, '_, '_> {
    /// 对 n·x+c=0 计算 n'=An 与 c'=sc−n'·t，并除以首个非零法向分量。
    /// 输出为唯一有理方程三分量，顺序 a、b、c；零法向视为非法输入。
    /// K 为输入最大规范分量位长，保守 O(K³) 位时间、O(K) 位暂存。无分配。
    /// 取消和容量错误原传，不交付部分载体；初始化各槽由当前调用独占。
    pub fn line_image<'o>(
        &self,
        line: RationalLineInput<'_, '_, '_>,
        output: [RationalSlot<'o>; 3],
        storage: &mut FieldStorage<'_, 7>,
        cancel: CancellationToken<'_>,
    ) -> Result<LineImage<'o>> {
        observe(cancel)?;
        if zero(line.a) && zero(line.b) {
            return Err(invalid());
        }
        let [a, b, p, q, sum, scaled, constant] = &mut storage.slots;
        let mut ops = FieldArithmetic {
            workspace: &mut storage.arithmetic,
            cancel,
        };
        let normal = [line.a, line.b];
        let nx = self.linear(0, normal, a.reborrow(), [p, q], &mut ops)?;
        let ny = self.linear(1, normal, b.reborrow(), [p, q], &mut ops)?;
        let s = self.scale(sum.reborrow(), [p, q], &mut ops)?;
        let sc = ops.mul(&s, line.c, scaled.reborrow())?;
        let tx = ops.mul(&nx, self.translation[0], p.reborrow())?;
        let ty = ops.mul(&ny, self.translation[1], q.reborrow())?;
        let shift = ops.add(&tx, &ty, sum.reborrow())?;
        let c = ops.sub(&sc, &shift, constant.reborrow())?;
        normalize_line(&nx, &ny, &c, output, &mut ops)
    }

    /// 精确计算 C'=AC+t 和 ρ'=sρ。ρ 必须严格正，输出顺序 h、k、ρ。
    /// K 为输入最大规范分量位长，保守 O(K³) 位时间、O(K) 位暂存。无分配。
    /// 取消和容量错误原传；初始和变换后的载体均使用同一坐标与长度单位。
    pub fn circle_image<'o>(
        &self,
        circle: RationalCircleInput<'_, '_, '_>,
        [h, k, rho]: [RationalSlot<'o>; 3],
        storage: &mut FieldStorage<'_, 3>,
        cancel: CancellationToken<'_>,
    ) -> Result<CircleImage<'o>> {
        observe(cancel)?;
        if !matches!(
            circle.radius_squared.numerator().sign(),
            IntegerSign::Positive
        ) {
            return Err(invalid());
        }
        let [p, q, sum] = &mut storage.slots;
        let mut ops = FieldArithmetic {
            workspace: &mut storage.arithmetic,
            cancel,
        };
        let center = [circle.h, circle.k];
        let x = self.linear(0, center, sum.reborrow(), [p, q], &mut ops)?;
        let x = ops.add(&x, self.translation[0], h)?;
        let y = self.linear(1, center, sum.reborrow(), [p, q], &mut ops)?;
        let y = ops.add(&y, self.translation[1], k)?;
        let s = self.scale(sum.reborrow(), [p, q], &mut ops)?;
        let radius_squared = ops.mul(&s, circle.radius_squared, rho)?;
        Ok(CircleImage {
            coefficients: [x, y, radius_squared],
        })
    }
}
