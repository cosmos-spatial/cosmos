//! 测试专用输入拥有存储及精确断言；生产代码不使用 Vec。
use cosmos_foundation::CancellationToken;
use cosmos_intersection::*;
use cosmos_numeric::*;
use core::cmp::Ordering;

pub struct Input {
    raw_n: Vec<u32>,
    raw_d: Vec<u32>,
    sign: IntegerSign,
    n: Vec<u32>,
    d: Vec<u32>,
}
impl Input {
    pub fn new(n: &[u32], sign: IntegerSign, d: &[u32]) -> Self {
        Self {
            raw_n: n.to_vec(),
            raw_d: d.to_vec(),
            sign,
            n: vec![0; n.len().max(1)],
            d: vec![0; d.len().max(1)],
        }
    }
    pub fn small(n: i32, d: u32) -> Self {
        let sign = if n == 0 {
            IntegerSign::Zero
        } else if n < 0 {
            IntegerSign::Negative
        } else {
            IntegerSign::Positive
        };
        let magnitude = n.unsigned_abs();
        Self::new(if n == 0 { &[] } else { core::slice::from_ref(&magnitude) }, sign, &[d])
    }
    pub fn view(&mut self) -> RationalRef<'_, '_> {
        let t = CancellationToken::empty();
        let n = integer_from_parts(self.sign, natural_from_canonical_limbs(&self.raw_n, t).unwrap(), t).unwrap();
        let d = integer_from_parts(IntegerSign::Positive, natural_from_canonical_limbs(&self.raw_d, t).unwrap(), t)
            .unwrap();
        let (nc, dc, gc, sc) = rational_normalization_capacity(&n, &d).unwrap();
        let mut g = vec![0; gc.limb_capacity()];
        let mut x = vec![0; sc.limb_capacity()];
        let mut y = x.clone();
        let mut z = x.clone();
        normalize_rational(&n, &d, &mut self.n, &mut self.d, &mut g, &mut x, &mut y, &mut z, &nc, &dc, &gc, &sc, t)
            .unwrap()
    }
}
pub fn small_inputs(values: [(i32, u32); 6]) -> [Input; 6] {
    values.map(|(n, d)| Input::small(n, d))
}
pub fn assert_small(v: &RationalRef<'_, '_>, n: i32, d: u32) {
    let sign = if n == 0 {
        IntegerSign::Zero
    } else if n < 0 {
        IntegerSign::Negative
    } else {
        IntegerSign::Positive
    };
    assert_eq!(v.numerator().sign() as u8, sign as u8);
    let magnitude = n.unsigned_abs();
    assert_eq!(v.numerator().magnitude().limbs(), if n == 0 { &[] } else { core::slice::from_ref(&magnitude) });
    assert_eq!(v.denominator().limbs(), &[d]);
}
pub fn assert_rational_pair(point: &ExactPoint<'_>, x: (i32, u32), y: (i32, u32)) {
    assert_small(point.x().as_rational().unwrap(), x.0, x.1);
    assert_small(point.y().as_rational().unwrap(), y.0, y.1);
}

pub fn run<'o>(
    inputs: &mut [Input; 6],
    work: &mut [u32],
    output: &'o mut [u32],
    capacity: &LineCircleCapacity,
    token: CancellationToken<'_>,
) -> cosmos_foundation::Result<CandidatePoints<'o>> {
    let [a, b, c, h, k, r] = inputs;
    let (a, b, c, h, k, r) = (a.view(), b.view(), c.view(), h.view(), k.view(), r.view());
    line_circle_candidates(
        LineCircleInput {
            a: &a,
            b: &b,
            c: &c,
            h: &h,
            k: &k,
            radius_squared: &r,
        },
        work,
        output,
        capacity,
        token,
    )
}

pub fn view<'s, 'o>(coordinate: &'s ExactCoordinate<'o>) -> QuadraticRef<'s, 'o, 'o> {
    let sizes = coordinate
        .view_capacity()
        .unwrap()
        .map(|(s, r, c)| (s.limb_capacity(), r.limb_capacity(), c.limb_capacity()))
        .unwrap_or((0, 0, 0));
    let mut s = vec![0; sizes.0];
    let mut r = vec![0; sizes.1];
    let mut c = vec![0; sizes.2];
    // 编译期证明：返回视图不借这三份马上释放的分类区。
    coordinate
        .quadratic_view(&mut s, &mut r, &mut c, CancellationToken::empty())
        .unwrap()
}

pub fn compare(left: &QuadraticRef<'_, '_, '_>, right: &QuadraticRef<'_, '_, '_>, bits: u64) -> Ordering {
    let cap = quadratic_comparison_capacity(bits).unwrap();
    let n = cap.comparison_capacity().limb_capacity();
    let w = cap.workspace_capacity().limb_capacity();
    let mut cs: [Vec<u32>; 18] = core::array::from_fn(|_| vec![0; n]);
    let mut rs: [Vec<u32>; 8] = core::array::from_fn(|_| vec![0; w]);
    let [
        c0,
        c1,
        c2,
        c3,
        c4,
        c5,
        c6,
        c7,
        c8,
        c9,
        c10,
        c11,
        c12,
        c13,
        c14,
        c15,
        c16,
        c17,
    ] = &mut cs;
    let slots = [
        RationalSlot {
            numerator: c0,
            denominator: c1,
        },
        RationalSlot {
            numerator: c2,
            denominator: c3,
        },
        RationalSlot {
            numerator: c4,
            denominator: c5,
        },
        RationalSlot {
            numerator: c6,
            denominator: c7,
        },
        RationalSlot {
            numerator: c8,
            denominator: c9,
        },
        RationalSlot {
            numerator: c10,
            denominator: c11,
        },
        RationalSlot {
            numerator: c12,
            denominator: c13,
        },
        RationalSlot {
            numerator: c14,
            denominator: c15,
        },
        RationalSlot {
            numerator: c16,
            denominator: c17,
        },
    ];
    let [r0, r1, r2, r3, r4, r5, r6, r7] = &mut rs;
    compare_quadratic(
        left,
        right,
        QuadraticWorkspace {
            comparisons: slots,
            arithmetic: RationalWorkspace {
                r0,
                r1,
                r2,
                r3,
                r4,
                r5,
                r6,
                r7,
            },
        },
        &cap,
        CancellationToken::empty(),
    )
    .unwrap()
}

pub fn assert_radical(coordinate: &ExactCoordinate<'_>, center: (i32, u32), positive: bool, radicand: (i32, u32)) {
    assert!(coordinate.as_rational().is_none());
    let mut a = Input::small(center.0, center.1);
    let mut b = Input::small(radicand.0, radicand.1);
    let (a, b) = (a.view(), b.view());
    let (sc, rc, tc) = rational_square_capacity(&b).unwrap();
    let mut s = vec![0; sc.limb_capacity()];
    let mut r = vec![0; rc.limb_capacity()];
    let mut t = vec![0; tc.limb_capacity()];
    let expected = QuadraticRef::irrational(
        &a,
        if positive {
            QuadraticBranch::Positive
        } else {
            QuadraticBranch::Negative
        },
        &b,
        &mut s,
        &mut r,
        &mut t,
        &sc,
        &rc,
        &tc,
        CancellationToken::empty(),
    )
    .unwrap();
    assert_eq!(compare(&view(coordinate), &expected, 1024), Ordering::Equal);
}
