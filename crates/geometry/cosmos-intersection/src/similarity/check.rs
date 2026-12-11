use super::parameter::{RationalSimilarity, zero};
use crate::{PointInput, RationalCircleInput, RationalLineInput, point_components::decompose};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_numeric::{FieldArithmetic, FieldStorage, RationalRef, RationalSlot, same_rational};

impl RationalSimilarity<'_, '_, '_> {
    /// 独立核对 q 的逆关系 Aᵀ(q−t)=sp。先分开有理中心与实际根项，
    /// 后者按符号及有理平方比较，允许两个表示采用不同二次根基。
    /// T 为参与数值的最大分量位数，工作区单槽按 64(T+1) 位提供。
    /// 常数次有理算术，时间 O(T³)，O(T) 位独占暂存，无分配。
    pub fn checks_point_image(
        &self, source: PointInput<'_, '_, '_>, image: PointInput<'_, '_, '_>,
        storage: &mut FieldStorage<'_, 16>, cancel: CancellationToken<'_>,
    ) -> Result<bool> {
        let [a, b, c, d, x, y, p, q, result, expected, factor0, ratio0, factor1, ratio1, sq0, sq1] =
            &mut storage.slots;
        let mut ops = FieldArithmetic { workspace: &mut storage.arithmetic, cancel };
        let src = decompose(source, factor0.reborrow(), ratio0.reborrow(), &mut ops)?;
        let dst = decompose(image, factor1.reborrow(), ratio1.reborrow(), &mut ops)?;
        let s = self.scale(a.reborrow(), [b, c], &mut ops)?;
        if !self.check_center(src.center(), dst.center(), &s,
            [b, c, d, x, y, p], &mut ops)? {
            return Ok(false);
        }

        let [px, py] = src.coefficients();
        let [qx, qy] = dst.coefficients();
        for (axis, component) in [px, py].into_iter().enumerate() {
            let lhs = self.transpose_axis(axis, [qx, qy], result.reborrow(), [p, q], &mut ops)?;
            let rhs = ops.mul(&s, component, expected.reborrow())?;
            if zero(&lhs) && zero(&rhs) { continue; }
            let (Some(dl), Some(dr)) = (dst.radicand(), src.radicand()) else { return Ok(false); };
            if core::mem::discriminant(&lhs.numerator().sign()) != core::mem::discriminant(&rhs.numerator().sign()) {
                return Ok(false);
            }
            let lhs_result = ops.mul(&lhs, &lhs, sq0.reborrow())?;
            let lhs2 = ops.mul(&lhs_result, dl, p.reborrow())?;
            let rhs_result = ops.mul(&rhs, &rhs, sq1.reborrow())?;
            let rhs2 = ops.mul(&rhs_result, dr, q.reborrow())?;
            if !same_rational(&lhs2, &rhs2, cancel)? { return Ok(false); }
        }
        Ok(true)
    }

    /// 核对冻结像直线在映射拉回后正比于规范原线，并检查像键的首个非零法向系数为 1。
    /// 常数次有理运算，不依赖正向构造的归一化公式。位宽和独占条件同点逆核验。
    pub fn checks_line_image(
        &self, source: RationalLineInput<'_, '_, '_>, image: RationalLineInput<'_, '_, '_>,
        storage: &mut FieldStorage<'_, 16>, cancel: CancellationToken<'_>,
    ) -> Result<bool> {
        let pivot = if zero(source.a) { 1 } else { 0 };
        let first = if zero(image.a) { image.b } else { image.a };
        if !is_one(first) { return Ok(false); }
        let [x, y, p, q, r, l, rhs, u, z, ..] = &mut storage.slots;
        let mut ops = FieldArithmetic { workspace: &mut storage.arithmetic, cancel };
        let normal = [image.a, image.b];
        let vx = self.transpose_axis(0, normal, x.reborrow(), [p, q], &mut ops)?;
        let vy = self.transpose_axis(1, normal, y.reborrow(), [p, q], &mut ops)?;
        let scale = [&vx, &vy][pivot];
        let normal_pivot = [source.a, source.b][pivot];
        if zero(scale) || zero(normal_pivot) { return Ok(false); }
        let term = ops.mul(scale, [source.a, source.b][1 - pivot], rhs.reborrow())?;
        let other = ops.mul(normal_pivot, [&vx, &vy][1 - pivot], z.reborrow())?;
        if !same_rational(&term, &other, cancel)? { return Ok(false); }
        let a = ops.mul(image.a, self.translation[0], p.reborrow())?;
        let b = ops.mul(image.b, self.translation[1], q.reborrow())?;
        let shift = ops.add(&a, &b, r.reborrow())?;
        let lhs = ops.add(&shift, image.c, l.reborrow())?;
        let rhs = ops.mul(scale, source.c, u.reborrow())?;
        let lhs = ops.mul(&lhs, normal_pivot, z.reborrow())?;
        same_rational(&lhs, &rhs, cancel)
    }

    /// 以圆心逆关系和 ρ'=sρ 核对圆的完整值。位宽、时间和独占条件同点逆核验。
    pub fn checks_circle_image(
        &self, p: RationalCircleInput<'_, '_, '_>, q: RationalCircleInput<'_, '_, '_>,
        storage: &mut FieldStorage<'_, 16>, cancel: CancellationToken<'_>,
    ) -> Result<bool> {
        let [a, b, c, d, x, y, r, ..] = &mut storage.slots;
        let mut ops = FieldArithmetic { workspace: &mut storage.arithmetic, cancel };
        let s = self.scale(a.reborrow(), [b, c], &mut ops)?;
        if !self.check_center([p.h, p.k], [q.h, q.k], &s, [b, c, d, x, y, r], &mut ops)? {
            return Ok(false);
        }
        let expected = ops.mul(&s, p.radius_squared, b.reborrow())?;
        same_rational(&expected, q.radius_squared, cancel)
    }

    fn check_center(
        &self, p: [&RationalRef<'_, '_>; 2], q: [&RationalRef<'_, '_>; 2], s: &RationalRef<'_, '_>,
        [x, y, out, n, a, b]: [&mut RationalSlot<'_>; 6], ops: &mut FieldArithmetic<'_, '_, '_>,
    ) -> Result<bool> {
        let x = ops.sub(q[0], self.translation[0], x.reborrow())?;
        let y = ops.sub(q[1], self.translation[1], y.reborrow())?;
        for (axis, coordinate) in p.into_iter().enumerate() {
            let lhs = self.transpose_axis(axis, [&x, &y], out.reborrow(), [a, b], ops)?;
            let rhs = ops.mul(s, coordinate, n.reborrow())?;
            if !same_rational(&lhs, &rhs, ops.cancel)? { return Ok(false); }
        }
        Ok(true)
    }

    /// 列向量直接与输入点积，避免借用正向行混合及其符号分支。
    fn transpose_axis<'o>(
        &self, axis: usize, [x, y]: [&RationalRef<'_, '_>; 2], out: RationalSlot<'o>,
        [p, q]: [&mut RationalSlot<'_>; 2], ops: &mut FieldArithmetic<'_, '_, '_>,
    ) -> Result<RationalRef<'o, 'o>> {
        if axis == 0 {
            let p = ops.mul(self.a, x, p.reborrow())?;
            let q = ops.mul(self.b, y, q.reborrow())?;
            return ops.add(&p, &q, out);
        }
        let p = ops.mul(self.b, x, p.reborrow())?;
        let q = ops.mul(self.a, y, q.reborrow())?;
        if self.reverses_orientation() { ops.sub(&p, &q, out) } else { ops.sub(&q, &p, out) }
    }
}

fn is_one(value: &RationalRef<'_, '_>) -> bool {
    matches!(value.numerator().sign(), cosmos_numeric::IntegerSign::Positive)
        && value.numerator().magnitude().limbs() == [1] && value.denominator().limbs() == [1]
}
