use super::{polar, support::Support, super::line_projection::scalar::{Numbers, Scalar, Value, as_input}};
use crate::error::{capacity_error, observe};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{ArcDirection, FragmentInputLimbs, PointInput, PrimitiveFragment, RationalInputLimbs,
    squared_point_distance, squared_point_distance_check, stationary_on_arc};
use cosmos_numeric::{FieldArithmetic, FieldStorage, IntegerSign::{self, Negative, Positive, Zero},
    QuadraticBranch, RationalRef, RationalSlot, field_integer};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use core::cmp::Ordering::{Greater, Less};

pub(super) struct Evaluator<'l> {
    slots: usize,
    field: BudgetedScratch<'l, u32>,
}

pub(super) fn integer<'a>(value: i32, magnitude: &'a [u32; 1]) -> RationalInputLimbs<'a> {
    let sign = match value.cmp(&0) { Less => Negative, Greater => Positive, _ => Zero };
    RationalInputLimbs { sign, numerator: if value == 0 { &[] } else { magnitude }, denominator: &[1] }
}

pub(super) fn rational(value: RationalInputLimbs<'_>) -> Value<'_> { Value { center: value, radical: None } }

pub(super) fn value_bits(k: u64) -> Result<u64> {
    // 输入分量位宽 K。直线垂足系数展开至多 11K+3；两轴位移平方相加不越过 52K+20。
    // 径向根内数至多 13K+7；检查的两份加权根幅值各至多 17K+11，合根至多 51K+36。
    // 端点同域比及两轴原分量平方小于此界。预留余量给中间进位和有理规划。
    k.checked_add(1).and_then(|v| v.checked_mul(64)).ok_or_else(capacity_error)
}

impl<'l> Evaluator<'l> {
    pub(super) fn new(slots: usize, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>) -> Result<Self> {
        let outputs = FieldStorage::<6>::words([slots; 6], 0)?;
        let operation = FieldStorage::<16>::words([slots; 16], slots)?;
        let linear = FieldStorage::<10>::words([slots; 10], slots)?;
        let capacity = outputs.checked_add(operation).and_then(|x| x.checked_add(linear)).ok_or_else(capacity_error)?;
        Ok(Self { slots, field: BudgetedScratch::try_allocate_filled(ledger, capacity, 0, cancel)? })
    }

    /// @brief 求闭片上足以决定所有最近材料的精确极值。
    /// @pre 片段来自同一个已签发区域，查询为 P0。两端点可处在不同二次域。
    /// @post 驻点落在闭支撑内时产生唯一足点。其余交付两端供严格比较。圆心退化交付整个闭弧。
    /// @complexity 每片至多两次发射，O(K³) 位时间和 O(K) 位复用暂存，K 为幅值许可。
    /// @note 签发路径以切向坐标解直线、用独立极角序确认圆弧，并从足点和端点按轴重建平方距。
    pub(super) fn edge(
        &mut self, input: &FragmentInputLimbs<'_>, query: [RationalInputLimbs<'_>; 2], checked: bool,
        numbers: &mut Numbers<'_, '_>, mut emit: impl FnMut(Value<'_>, Support<'_>, &mut Numbers<'_, '_>) -> Result<()>,
    ) -> Result<()> {
        let cancel = numbers.cancel;
        observe(cancel)?;
        let q = query.map(|v| field_integer(v.sign, v.numerator, cancel));
        let [qx, qy] = q;
        let [qx, qy] = [qx?, qy?];
        let q = [&qx, &qy];
        let raw = input.reborrow(numbers.words.as_mut_slice(), cancel)?;
        let view = raw.view(numbers.words.as_mut_slice(), cancel)?;
        let w = self.slots;
        let (stored, workspace) = self.field.as_mut_slice().split_at_mut(FieldStorage::<6>::words([w; 6], 0)?);
        let (main, linear) = workspace.split_at_mut(FieldStorage::<16>::words([w; 16], w)?);
        let FieldStorage { slots: [x, xr, y, yr, mut d, mut dr], .. } =
            FieldStorage::from_buffer(stored, [w; 6], 0)?;
        let fragment = view.fragment();
        let endpoints = match fragment {
            PrimitiveFragment::Segment { endpoints, .. } | PrimitiveFragment::Arc { endpoints, .. } => endpoints,
        };
        // 独立核验总是检查原闭端点。构造仅在没有闭域驻点时才需要比较两端。
        if checked {
            for (endpoint, point) in endpoints.into_iter().zip(input.endpoints) {
                let d2 = point_distance(endpoint, q, [d.reborrow(), dr.reborrow()], main, linear, w, true, cancel)?;
                emit(d2.input(), Support::Point(point), numbers)?;
            }
        }
        match fragment {
            PrimitiveFragment::Segment { line, .. } => {
                let [px, py] = line_foot([line.a, line.b, line.c], q, [x, y],
                    FieldStorage::from_buffer(main, [w; 8], w)?, checked, cancel)?;
                let [px, py] = [Scalar { center: px, radical: None }, Scalar { center: py, radical: None }];
                let foot = [px.input(), py.input()];
                // 任一非恒定轴都给出闭段上的一一仿射参数。
                let axis = if checked { usize::from(nonzero(line.a)) } else { usize::from(!nonzero(line.b)) };
                let [a, b] = input.endpoints.map(|p| p[axis]);
                let left = numbers.cmp(foot[axis], a)?;
                let right = numbers.cmp(foot[axis], b)?;
                if left != right || left == core::cmp::Ordering::Equal {
                    let [vx, vy] = [px.quadratic(numbers)?, py.quadratic(numbers)?];
                    let d2 = point_distance(PointInput { x: &vx, y: &vy }, q, [d, dr], main, linear, w, checked, cancel)?;
                    return emit(d2.input(), Support::Point(foot), numbers);
                }
            }
            PrimitiveFragment::Arc { circle, endpoints, direction } => {
                let center = [as_input(circle.h), as_input(circle.k)].map(rational);
                if numbers.cmp(center[0], rational(query[0]))? == core::cmp::Ordering::Equal
                    && numbers.cmp(center[1], rational(query[1]))? == core::cmp::Ordering::Equal {
                    let support = Support::Arc { endpoints: input.endpoints, direction };
                    return emit(rational(as_input(circle.radius_squared)), support, numbers);
                }
                let ([px, py], d2) = arc_foot([circle.h, circle.k, circle.radius_squared], q, [x, xr, y, yr],
                    [d.reborrow(), dr.reborrow()], FieldStorage::from_buffer(main, [w; 16], w)?, checked, cancel)?;
                let [vx, vy] = [px.quadratic(numbers)?, py.quadratic(numbers)?];
                let p = PointInput { x: &vx, y: &vy };
                let foot = [px.input(), py.input()];
                let contains = if checked {
                    let [a, b] = input.endpoints;
                    let interval = if matches!(direction, ArcDirection::Clockwise) { [b, a] } else { [a, b] };
                    polar::contains(interval, foot, center, numbers)?
                } else {
                    stationary_on_arc(endpoints, circle, direction, p, numbers.words.as_mut_slice(), &numbers.compare, cancel)?
                };
                if contains {
                    if let Some(d2) = d2 { return emit(d2.input(), Support::Point(foot), numbers); }
                    let squared = point_distance(p, q, [d, dr], main, linear, w, true, cancel)?;
                    return emit(squared.input(), Support::Point(foot), numbers);
                }
            }
        }
        if !checked {
            for (endpoint, point) in endpoints.into_iter().zip(input.endpoints) {
                let d2 = point_distance(endpoint, q, [d.reborrow(), dr.reborrow()], main, linear, w, false, cancel)?;
                emit(d2.input(), Support::Point(point), numbers)?;
            }
        }
        Ok(())
    }
}

fn point_distance<'o>(
    point: PointInput<'_, '_, '_>, q: [&RationalRef<'_, '_>; 2], out: [RationalSlot<'o>; 2],
    main: &mut [u32], linear: &mut [u32], w: usize, checked: bool, cancel: CancellationToken<'_>,
) -> Result<Scalar<'o>> {
    let mut main = FieldStorage::from_buffer(main, [w; 12], w)?;
    if checked {
        let mut linear = FieldStorage::from_buffer(linear, [w; 10], w)?;
        squared_point_distance_check(point, q, out, &mut main, &mut linear, cancel).map(Into::into)
    } else {
        squared_point_distance(point, q, out, &mut main, cancel).map(Into::into)
    }
}

fn line_foot<'o>(
    [a, b, c]: [&RationalRef<'_, '_>; 3], [qx, qy]: [&RationalRef<'_, '_>; 2],
    [x, y]: [RationalSlot<'o>; 2], mut storage: FieldStorage<'_, 8>, checked: bool, cancel: CancellationToken<'_>,
) -> Result<[RationalRef<'o, 'o>; 2]> {
    let [norm, mut_a, mut_b, first, second, offset, mut_left, mut_right] = &mut storage.slots;
    let mut ops = FieldArithmetic { workspace: &mut storage.arithmetic, cancel };
    let aa = ops.mul(a, a, mut_a.reborrow())?;
    let bb = ops.mul(b, b, mut_b.reborrow())?;
    let n = ops.add(&aa, &bb, norm.reborrow())?;
    if checked {
        // 切向标量 bQx−aQy 不随垂直投影改变。与原直线方程联解。
        let bqx = ops.mul(b, qx, first.reborrow())?;
        let aqy = ops.mul(a, qy, second.reborrow())?;
        let t = ops.sub(&bqx, &aqy, offset.reborrow())?;
        let bt = ops.mul(b, &t, mut_left.reborrow())?;
        let ac = ops.mul(a, c, mut_right.reborrow())?;
        let xn = ops.sub(&bt, &ac, first.reborrow())?;
        let x = ops.div(&xn, &n, x)?;
        let at = ops.mul(a, &t, mut_left.reborrow())?.into_negated();
        let bc = ops.mul(b, c, mut_right.reborrow())?;
        let yn = ops.sub(&at, &bc, second.reborrow())?;
        return Ok([x, ops.div(&yn, &n, y)?]);
    }
    let aqx = ops.mul(a, qx, first.reborrow())?;
    let bqy = ops.mul(b, qy, second.reborrow())?;
    let dot = ops.add(&aqx, &bqy, mut_left.reborrow())?;
    let f = ops.add(&dot, c, mut_right.reborrow())?;
    let f = ops.div(&f, &n, offset.reborrow())?;
    let ax = ops.mul(a, &f, first.reborrow())?;
    let by = ops.mul(b, &f, second.reborrow())?;
    Ok([ops.sub(qx, &ax, x)?, ops.sub(qy, &by, y)?])
}

fn arc_foot<'o, 'd>(
    [h, k, rho]: [&RationalRef<'_, '_>; 3], [qx, qy]: [&RationalRef<'_, '_>; 2],
    [x, xr, y, yr]: [RationalSlot<'o>; 4], [d, dr]: [RationalSlot<'d>; 2], mut storage: FieldStorage<'_, 16>,
    checked: bool, cancel: CancellationToken<'_>,
) -> Result<([Scalar<'o>; 2], Option<Scalar<'d>>)> {
    let [x_delta, y_delta, x_square, y_square, length, ratio, product, constant, variance,
        spare, x_root, y_root, spare_x, spare_y, x_ratio, y_ratio] = &mut storage.slots;
    let mut ops = FieldArithmetic { workspace: &mut storage.arithmetic, cancel };
    let dx = ops.sub(qx, h, x_delta.reborrow())?;
    let dy = ops.sub(qy, k, y_delta.reborrow())?;
    let xx = ops.mul(&dx, &dx, x_square.reborrow())?;
    let yy = ops.mul(&dy, &dy, y_square.reborrow())?;
    let length = ops.add(&xx, &yy, length.reborrow())?;
    // 构造先提公共比例 ρ/D。核验先求各轴方向余弦平方，分别乘回原平方半径。
    let (vx, vy) = if checked {
        let xx = ops.div(&xx, &length, x_ratio.reborrow())?;
        let yy = ops.div(&yy, &length, y_ratio.reborrow())?;
        (ops.mul(&xx, rho, x_root.reborrow())?, ops.mul(&yy, rho, y_root.reborrow())?)
    } else {
        let ratio = ops.div(rho, &length, ratio.reborrow())?;
        (ops.mul(&xx, &ratio, x_root.reborrow())?, ops.mul(&yy, &ratio, y_root.reborrow())?)
    };
    let px = from_direction(h, &vx, dx.numerator().sign(), [x, xr], spare_x.reborrow(), &mut ops)?;
    let py = from_direction(k, &vy, dy.numerator().sign(), [y, yr], spare_y.reborrow(), &mut ops)?;
    let d2 = if checked { None } else {
        let sum = ops.add(&length, rho, constant.reborrow())?;
        let product = ops.mul(&length, rho, product.reborrow())?;
        let four = field_integer(Positive, &[4], cancel)?;
        let variance = ops.mul(&product, &four, variance.reborrow())?;
        Some(Scalar::root(&sum, &variance, QuadraticBranch::Negative, [d, dr], spare.reborrow(), &mut ops)?)
    };
    Ok(([px, py], d2))
}

fn from_direction<'o>(
    center: &RationalRef<'_, '_>, variance: &RationalRef<'_, '_>, sign: IntegerSign,
    [out, root]: [RationalSlot<'o>; 2], spare: RationalSlot<'_>, ops: &mut FieldArithmetic<'_, '_, '_>,
) -> Result<Scalar<'o>> {
    if matches!(sign, Zero) { return Ok(Scalar { center: center.copy_to(out, ops.cancel)?, radical: None }); }
    let branch = if matches!(sign, Positive) { QuadraticBranch::Positive } else { QuadraticBranch::Negative };
    Scalar::root(center, variance, branch, [out, root], spare, ops)
}

fn nonzero(value: &RationalRef<'_, '_>) -> bool { !matches!(value.numerator().sign(), Zero) }
