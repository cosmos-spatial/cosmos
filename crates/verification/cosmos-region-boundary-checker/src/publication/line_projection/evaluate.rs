use super::{narrow, scalar::{Numbers, Scalar, Value}};
use crate::error::{capacity_error, observe};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{
    ArcDirection, FragmentInputLimbs, PointInput, PrimitiveFragment, RationalCircleInput,
    linear_image, stationary_on_arc,
};
use cosmos_numeric::{
    FieldArithmetic, FieldStorage, QuadraticBranch::{self, Negative, Positive}, RationalRef, RationalSlot,
};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use core::cmp::Ordering;

pub(super) struct Frame<'a, 'p> {
    pub(super) direction: [&'a RationalRef<'p, 'p>; 2],
    pub(super) norm2: RationalRef<'a, 'a>,
    norm4: RationalRef<'a, 'a>,
    bias: RationalRef<'a, 'a>,
    narrow: Option<[i128; 2]>,
}

impl<'a, 'p> Frame<'a, 'p> {
    pub(super) fn new(
        params: &'a [RationalRef<'p, 'p>; 4], storage: FieldStorage<'a, 5>,
        narrow: Option<[i128; 2]>, cancel: CancellationToken<'_>,
    ) -> Result<Self> {
        let [x, y, dx, dy] = params;
        let direction = [dx, dy];
        let FieldStorage { slots: [n, square, bias, mut p, mut q], mut arithmetic } = storage;
        let mut ops = FieldArithmetic { workspace: &mut arithmetic, cancel };
        let norm2 = dot(direction, direction, n, &mut p, &mut q, &mut ops)?;
        let norm4 = ops.mul(&norm2, &norm2, square)?;
        let bias = dot([x, y], direction, bias, &mut p, &mut q, &mut ops)?;
        Ok(Self { direction, norm2, norm4, bias, narrow })
    }

    /// s=d·P 比较后只对保留的端点做正斜率转换，避免每条闭边重复约分。
    /// 输入已为规范二次实数，非零有理缩放保持非平方。
    pub(super) fn convert<'o>(
        &self, value: &Scalar<'_>, storage: FieldStorage<'o, 3>, cancel: CancellationToken<'_>,
    ) -> Result<Scalar<'o>> {
        let FieldStorage { slots: [center, root, temp], mut arithmetic } = storage;
        let mut ops = FieldArithmetic { workspace: &mut arithmetic, cancel };
        let shifted = ops.sub(&value.center, &self.bias, temp)?;
        let center = ops.div(&shifted, &self.norm2, center)?;
        let radical = value.radical.as_ref().map(|(branch, b)| {
            Ok((*branch, ops.div(b, &self.norm4, root)?))
        }).transpose()?;
        Ok(Scalar { center, radical })
    }
}

pub(super) struct Evaluator<'l> {
    slots: usize,
    field: BudgetedScratch<'l, u32>,
}

impl<'l> Evaluator<'l> {
    pub(super) fn new(slots: usize, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>) -> Result<Self> {
        let words = FieldStorage::<24>::words([slots; 24], slots)?;
        Ok(Self { slots, field: BudgetedScratch::try_allocate_filled(ledger, words, 0, cancel)? })
    }

    pub(super) fn endpoint<'a>(
        &'a mut self, value: Value<'_>, frame: &Frame<'_, '_>, numbers: &mut Numbers<'_, '_>,
    ) -> Result<Scalar<'a>> {
        let value = numbers.scalar(value)?;
        frame.convert(&value, self.field_storage()?, numbers.cancel)
    }

    /// 受控数值区顺序借给生产或独立核验。只共享容量和存储，不共享双方派生值。
    pub(super) fn workspace(&mut self) -> (usize, &mut [u32]) { (self.slots, self.field.as_mut_slice()) }

    pub(super) fn field_storage<const N: usize>(&mut self) -> Result<FieldStorage<'_, N>> {
        FieldStorage::from_buffer(self.field.as_mut_slice(), [self.slots; N], self.slots)
    }

    /// 单点产生两个相同的端值。直接取线性像，无需退化的边或角域。
    pub(super) fn point<R>(
        &mut self, [x, y]: [Value<'_>; 2], frame: &Frame<'_, '_>, numbers: &mut Numbers<'_, '_>,
        receive: impl FnOnce([Value<'_>; 2]) -> Result<R>,
    ) -> Result<R> {
        let (x, y) = (numbers.scalar(x)?, numbers.scalar(y)?);
        let (x, y) = (x.quadratic(numbers)?, y.quadratic(numbers)?);
        let point = PointInput { x: &x, y: &y };
        let w = self.slots;
        let (values, work) = self.field.as_mut_slice().split_at_mut(FieldStorage::<2>::words([w; 2], 0)?);
        let out = FieldStorage::from_buffer(values, [w; 2], 0)?.slots;
        let s: Scalar<'_> = linear_image(point, frame.direction, out,
            &mut FieldStorage::from_buffer(work, [w; 6], w)?, numbers.cancel)?.into();
        receive([s.input(), s.input()])
    }

    /// 实际闭片经连续线性映射给出一个闭区间。完备极值只可能来自两端与至多两驻点。
    /// 通用生产使用已验证的原坐标角序。
    /// K 为此调用的实际分量位长许可，每片保守 O(K³) 位时间，独占工作 O(K) 位。
    pub(super) fn range<R>(
        &mut self, input: &FragmentInputLimbs<'_>, frame: &Frame<'_, '_>, numbers: &mut Numbers<'_, '_>,
        receive: impl FnOnce([Value<'_>; 2]) -> Result<R>,
    ) -> Result<R> {
        observe(numbers.cancel)?;
        if let Some(bounds) = frame.narrow.and_then(|d| narrow::fragment(input, d)) {
            let [a, b] = bounds.map(narrow::SmallValue::from);
            return receive([a.input(), b.input()]);
        }
        let cancel = numbers.cancel;
        let data = input.reborrow(numbers.words.as_mut_slice(), cancel)?;
        let view = data.view(numbers.words.as_mut_slice(), cancel)?;
        let fragment = view.fragment();
        let endpoints = match fragment {
            PrimitiveFragment::Segment { endpoints, .. } | PrimitiveFragment::Arc { endpoints, .. } => endpoints,
        };
        let w = self.slots;
        let (values, work) = self.field.as_mut_slice().split_at_mut(FieldStorage::<8>::words([w; 8], 0)?);
        let FieldStorage { slots: [a, ar, b, br, c, cr, d, dr], .. } = FieldStorage::from_buffer(values, [w; 8], 0)?;
        let a = linear_image(endpoints[0], frame.direction, [a, ar], &mut FieldStorage::from_buffer(work, [w; 6], w)?, cancel)?.into();
        let b = linear_image(endpoints[1], frame.direction, [b, br], &mut FieldStorage::from_buffer(work, [w; 6], w)?, cancel)?.into();
        let order = numbers.cmp_refs(&a, &b)?;
        let (lo, hi) = if let PrimitiveFragment::Arc { circle, direction, .. } = fragment {
            let contains = producer_membership(endpoints, circle, direction, frame, work, w, numbers)?;
            let FieldStorage { slots: [center, variance, mut p, mut q, mut root], mut arithmetic } =
                FieldStorage::from_buffer(work, [w; 5], w)?;
            let mut ops = FieldArithmetic { workspace: &mut arithmetic, cancel };
            let center = dot([circle.h, circle.k], frame.direction, center, &mut p, &mut q, &mut ops)?;
            let variance = ops.mul(circle.radius_squared, &frame.norm2, variance)?;
            let (mut lo, mut hi) = if order == Ordering::Greater { (b, a) } else { (a, b) };
            if contains[0] { lo = Scalar::root(&center, &variance, Negative, [c, cr], root.reborrow(), &mut ops)?; }
            if contains[1] { hi = Scalar::root(&center, &variance, Positive, [d, dr], root.reborrow(), &mut ops)?; }
            (lo, hi)
        } else if order == Ordering::Greater { (b, a) } else { (a, b) };
        receive([lo.input(), hi.input()])
    }
}

fn producer_membership(
    endpoints: [PointInput<'_, '_, '_>; 2], circle: RationalCircleInput<'_, '_, '_>, direction: ArcDirection,
    frame: &Frame<'_, '_>, work: &mut [u32], w: usize, numbers: &mut Numbers<'_, '_>,
) -> Result<[bool; 2]> {
    let cancel = numbers.cancel;
    let FieldStorage { slots: [ratio, mut square, mut variance, mut spare, mut x, mut xr, mut y, mut yr], mut arithmetic } =
        FieldStorage::from_buffer(work, [w; 8], w)?;
    let mut ops = FieldArithmetic { workspace: &mut arithmetic, cancel };
    let ratio = ops.div(circle.radius_squared, &frame.norm2, ratio)?;
    let mut contains = [false; 2];
    for (slot, branch) in contains.iter_mut().zip([Negative, Positive]) {
        let [dx, dy] = frame.direction;
        let px = axis(circle.h, dx, &ratio, branch, [x.reborrow(), xr.reborrow()], &mut square, &mut variance, &mut spare, &mut ops)?;
        let py = axis(circle.k, dy, &ratio, branch, [y.reborrow(), yr.reborrow()], &mut square, &mut variance, &mut spare, &mut ops)?;
        let [x, y] = [px.quadratic(numbers)?, py.quadratic(numbers)?];
        *slot = stationary_on_arc(endpoints, circle, direction, PointInput { x: &x, y: &y },
            numbers.words.as_mut_slice(), &numbers.compare, cancel)?;
    }
    Ok(contains)
}

fn axis<'a>(
    center: &RationalRef<'_, '_>, d: &RationalRef<'_, '_>, ratio: &RationalRef<'_, '_>,
    branch: QuadraticBranch, [out, root]: [RationalSlot<'a>; 2], square: &mut RationalSlot<'_>,
    variance: &mut RationalSlot<'_>, spare: &mut RationalSlot<'_>, ops: &mut FieldArithmetic<'_, '_, '_>,
) -> Result<Scalar<'a>> {
    use cosmos_numeric::IntegerSign;
    let branch = match d.numerator().sign() {
        IntegerSign::Zero => return Ok(Scalar { center: center.copy_to(out, ops.cancel)?, radical: None }),
        IntegerSign::Positive => branch,
        IntegerSign::Negative => if matches!(branch, Positive) { Negative } else { Positive },
    };
    let square = ops.mul(d, d, square.reborrow())?;
    let variance = ops.mul(&square, ratio, variance.reborrow())?;
    Scalar::root(center, &variance, branch, [out, root], spare.reborrow(), ops)
}

fn dot<'o>(
    [a, b]: [&RationalRef<'_, '_>; 2], [x, y]: [&RationalRef<'_, '_>; 2],
    out: RationalSlot<'o>, p: &mut RationalSlot<'_>, q: &mut RationalSlot<'_>,
    ops: &mut FieldArithmetic<'_, '_, '_>,
) -> Result<RationalRef<'o, 'o>> {
    let p = ops.mul(a, x, p.reborrow())?;
    let q = ops.mul(b, y, q.reborrow())?;
    ops.add(&p, &q, out)
}

pub(super) fn value_bits(input: u64) -> Result<u64> {
    // K 为输入规范分量位长。内积 ≤4K+1，平方范数 ≤4K+1；
    // 两独立加权根 u/v 各 ≤3K，u+v±2√uv ≤9K+3。
    // t 的中心不超过 12K+5，根内数不超过 17K+5。独立认证用两个世界坐标恢复 s，
    // 各轴乘系数加锚后再乘系数，各不超过 15K+6；求和不超过 30K+13。
    // 二次项乘两次平方范数不超过 25K+8。32(K+1) 另覆盖原语规划的两位余量。
    input.checked_add(1).and_then(|k| k.checked_mul(32)).ok_or_else(capacity_error)
}
