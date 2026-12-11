use cosmos_api::{
    CancellationState, CdtInput, ErrorCode, ErrorStage,
    IntegerSign, Point, RawPoint32, Region, polygon_minkowski_sum,
    polygon_minkowski_sum_with_cancel,
};


fn point([x, y]: [i32; 2]) -> Point {
    Point::try_from_i32(RawPoint32::new(x, y)).unwrap()
}
fn outer(points: &[Point]) -> Option<CdtInput<'_>> {
    Some(CdtInput {
        outer: points,
        holes: &[],
    })
}
fn rect([x, y]: [i32; 2], [u, v]: [i32; 2]) -> [Point; 4] {
    [[x, y], [u, y], [u, v], [x, v]].map(point)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Rat(i128, i128);

impl Rat {
    fn reduced(n: i128, d: i128) -> Self {
        let (mut a, mut b) = (n.abs(), d);
        while b != 0 {
            (a, b) = (b, a % b);
        }
        Self(n / a, d / a)
    }
    fn add(self, b: Self) -> Self {
        Self::reduced(self.0 * b.1 + self.1 * b.0, self.1 * b.1)
    }
    fn sub(self, b: Self) -> Self {
        self.add(Self(-b.0, b.1))
    }
    fn mul(self, b: Self) -> Self {
        Self::reduced(self.0 * b.0, self.1 * b.1)
    }
}

fn coordinates(p: cosmos_api::RegionPoint<'_>) -> [Rat; 2] {
    fn unsigned(words: &[u32]) -> i128 {
        words
            .iter()
            .rev()
            .fold(0, |sum, &limb| (sum << 32) + i128::from(limb))
    }
    p.0.map(|coordinate| {
        assert!(coordinate.radical().is_none());
        let q = coordinate.center();
        let magnitude = unsigned(q.numerator_limbs());
        Rat::reduced(
            if matches!(q.sign(), IntegerSign::Negative) {
                -magnitude
            } else {
                magnitude
            },
            unsigned(q.denominator_limbs()),
        )
    })
}

fn area2(region: &Region) -> Rat {
    (0..region.edge_count()).fold(Rat(0, 1), |sum, index| {
        let edge = region.edge(index).unwrap();
        let [[x, y], [u, v]] = edge
            .endpoints
            .map(|p| coordinates(region.point(p).unwrap()));
        sum.add(x.mul(v).sub(y.mul(u)))
    })
}

fn integer_bounds(region: &Region) -> [[i128; 2]; 2] {
    let mut lo = [i128::MAX; 2];
    let mut hi = [i128::MIN; 2];
    for id in 0..region.point_count() {
        for (axis, Rat(x, d)) in coordinates(region.point(id).unwrap())
            .into_iter()
            .enumerate()
        {
            assert_eq!(d, 1);
            lo[axis] = lo[axis].min(x);
            hi[axis] = hi[axis].max(x);
        }
    }
    [lo, hi]
}

#[test]
fn extreme_p0_convex_sum_exceeds_input_domain_and_is_owned() {
    let m = 1_000_000_000;
    let inputs = vec![rect([-m, -m], [m, m])];
    let sum = polygon_minkowski_sum(outer(&inputs[0]), outer(&inputs[0])).unwrap();
    drop(inputs);
    assert_eq!(sum.edge_count(), 4);
    assert_eq!(
        integer_bounds(&sum),
        [[-2_000_000_000; 2], [2_000_000_000; 2]]
    );
    assert_eq!(area2(&sum), Rat(32_000_000_000_000_000_000, 1));
}

#[test]
fn v_notch_generates_fractional_apex_and_exact_area() {
    let a = [
        [-20, -20],
        [20, -20],
        [20, 12],
        [6, 12],
        [0, 0],
        [-12, 12],
        [-20, 12],
    ]
    .map(point);
    let b = rect([-1, -1], [1, 1]);
    let sum = polygon_minkowski_sum(outer(&a), outer(&b)).unwrap();
    assert_eq!(
        (sum.walk_count(), sum.edge_count(), area2(&sum)),
        (1, 7, Rat(8056, 3))
    );
    assert!(
        (0..sum.point_count())
            .any(|i| coordinates(sum.point(i).unwrap()) == [Rat(-1, 3), Rat(7, 3)])
    );
}

#[test]
fn two_asymmetric_concave_l_shapes_have_ten_oriented_edges() {
    let a = [[0, 0], [3, 0], [3, 2], [1, 2], [1, 3], [0, 3]].map(point);
    let b = [[0, 0], [5, 0], [5, 5], [1, 5], [1, 8], [0, 8]].map(point);
    // 两原料各由两轴对齐矩形覆盖。四个矩形和的有效宽度自下而上为 8、6、4、2。
    let boundary = [
        [0, 0],
        [8, 0],
        [8, 7],
        [6, 7],
        [6, 8],
        [4, 8],
        [4, 10],
        [2, 10],
        [2, 11],
        [0, 11],
    ]
    .map(|point| point.map(|axis| Rat(axis, 1)));
    let sum = polygon_minkowski_sum(outer(&a), outer(&b)).unwrap();
    assert_eq!(
        (
            sum.walk_count(),
            sum.edge_count(),
            sum.point_count(),
            area2(&sum)
        ),
        (1, 10, 10, Rat(144, 1))
    );
    for (i, &from) in boundary.iter().enumerate() {
        let expected = [from, boundary[(i + 1) % boundary.len()]];
        assert!(
            (0..sum.edge_count()).any(|id| {
                sum.edge(id)
                    .unwrap()
                    .endpoints
                    .map(|p| coordinates(sum.point(p).unwrap()))
                    == expected
            }),
            "完整有向边 {expected:?} 缺失"
        );
    }
}

#[test]
fn hole_span_equality_removes_hole_and_preserves_other_holes() {
    let a = rect([0, 0], [20, 20]);
    let hole = rect([6, 6], [14, 14]);
    for (side, expected_walks, expected_area) in [(4, 2, 560), (8, 1, 784)] {
        let b = rect([0, 0], [side, side]);
        let sum = polygon_minkowski_sum(
            Some(CdtInput {
                outer: &a,
                holes: &[&hole],
            }),
            outer(&b),
        )
        .unwrap();
        assert_eq!(
            (sum.walk_count(), area2(&sum)),
            (expected_walks, Rat(2 * expected_area, 1))
        );
        if side == 4 {
            for [x, y] in [[10, 10], [10, 14], [14, 10], [14, 14]] {
                assert!(
                    (0..sum.point_count())
                        .any(|i| coordinates(sum.point(i).unwrap()) == [Rat(x, 1), Rat(y, 1)])
                );
            }
        }
    }
    let a = rect([0, 0], [60, 40]);
    let small = rect([2, 2], [6, 6]);
    let large = rect([20, 10], [40, 30]);
    let b = rect([0, 0], [4, 4]);
    let sum = polygon_minkowski_sum(
        Some(CdtInput {
            outer: &a,
            holes: &[&small, &large],
        }),
        outer(&b),
    )
    .unwrap();
    assert_eq!((sum.walk_count(), area2(&sum)), (2, Rat(5120, 1)));
}

#[test]
fn empty_and_invalid_would_be_filtered_holes() {
    let a = rect([0, 0], [20, 20]);
    let b = rect([0, 0], [8, 8]);
    let touching = rect([16, 4], [20, 8]);
    let outside = rect([22, 6], [26, 10]);
    let large = rect([2, 2], [18, 18]);
    let nested = rect([6, 6], [10, 10]);
    assert!(polygon_minkowski_sum(outer(&a), None).unwrap().is_empty());
    assert!(polygon_minkowski_sum(None, None).unwrap().is_empty());
    for holes in [
        &[&touching[..]][..],
        &[&outside[..]][..],
        &[&large[..], &nested[..]][..],
    ] {
        let material = Some(CdtInput { outer: &a, holes });
        assert_eq!(
            polygon_minkowski_sum(material, outer(&b))
                .err()
                .unwrap()
                .code,
            ErrorCode::ContractMismatch
        );
        assert_eq!(
            polygon_minkowski_sum(None, material).err().unwrap().code,
            ErrorCode::ContractMismatch
        );
    }
    let state = CancellationState::new();
    state.request_cancel();
    let error = polygon_minkowski_sum_with_cancel(None, None, state.token())
        .err()
        .unwrap();
    assert_eq!(
        (error.code, error.stage, error.input_index),
        (
            ErrorCode::Cancelled,
            Some(ErrorStage::InputValidation),
            None
        )
    );
}
