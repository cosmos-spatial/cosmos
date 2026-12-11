//! 由整数点独立构造载体与查询点，核对源弧准入和精确定位。

use cosmos_foundation::{CancellationToken, ErrorCode};
use cosmos_intersection::{
    ArcDirection, FragmentPointLocation, FragmentPointLocation::{End, Interior, Start},
    PointInput, PrimitiveFragment, QualifiedFragment, RationalCircleInput, SupportPredicates,
};
use cosmos_numeric::{IntegerSign, QuadraticRef, create_rational_from_i128, field_integer, quadratic_comparison_capacity};
use std::cmp::Ordering::{Equal, Greater, Less};

const TOKEN: CancellationToken<'static> = CancellationToken::empty();
type P = [i64; 2];
const ORIGIN: P = [0, 0];

fn power([x, y]: P, [h, k]: P) -> u128 {
    // 完整 int32 域的位移不超过 32 位，平方和不超过 65 位。
    let square = |a, b| (i128::from(a) - i128::from(b)).unsigned_abs().pow(2);
    square(x, h) + square(y, k)
}

fn angle([x, y]: P, [u, v]: P, [h, k]: P) -> std::cmp::Ordering {
    let [x, y, u, v] = [x - h, y - k, u - h, v - k].map(i128::from);
    let lower = |x, y| y < 0 || y == 0 && x < 0;
    lower(x, y)
        .cmp(&lower(u, v))
        .then_with(|| 0.cmp(&(x * v - y * u)))
}

fn contains(start: P, end: P, center: P, query: P, cw: bool, open: bool) -> bool {
    if power(query, center) != power(start, center) {
        return false;
    }
    if query == start || query == end {
        return !open;
    }
    let a = angle(start, query, center) != Greater;
    let b = angle(query, end, center) != Greater;
    let ccw = if angle(start, end, center) == Less {
        a && b
    } else {
        a || b
    };
    ccw != cw
}

fn with_points<const N: usize>(points: [P; N], check: impl FnOnce([PointInput<'_, '_, '_>; N])) {
    let rationals = points.map(|point| point.map(|n| create_rational_from_i128(i128::from(n), 1).unwrap()));
    let refs = rationals
        .each_ref()
        .map(|point| point.each_ref().map(|n| n.as_ref(TOKEN).unwrap()));
    let quadratics = refs
        .each_ref()
        .map(|point| point.each_ref().map(QuadraticRef::rational));
    check(quadratics.each_ref().map(|[x, y]| PointInput { x, y }));
}

fn source_arc(
    start: P,
    end: P,
    center: P,
    radius_squared: u128,
    cw: bool,
    run: impl FnOnce(PrimitiveFragment<'_, '_, '_>),
) {
    with_points([start, end], |endpoints| {
        let center = center.map(|n| create_rational_from_i128(i128::from(n), 1).unwrap());
        let [h, k] = center.each_ref().map(|n| n.as_ref(TOKEN).unwrap());
        let words: [u32; 4] = std::array::from_fn(|i| (radius_squared >> (32 * i)) as u32);
        let used = words.iter().rposition(|&word| word != 0).map_or(0, |i| i + 1);
        let sign = if used == 0 {
            IntegerSign::Zero
        } else {
            IntegerSign::Positive
        };
        let radius_squared = field_integer(sign, &words[..used], TOKEN).unwrap();
        let direction = if cw { ArcDirection::Clockwise } else { ArcDirection::Counterclockwise };
        run(PrimitiveFragment::Arc {
            circle: RationalCircleInput {
                h: &h,
                k: &k,
                radius_squared: &radius_squared,
            },
            endpoints,
            direction,
        });
    });
}

fn exercise(start: P, end: P, center: P, queries: &[P]) -> usize {
    let plan = quadratic_comparison_capacity(68).unwrap();
    let mut words = vec![0; plan.amplitude_layout().capacity()];
    let mut checked = 0;
    for cw in [false, true] {
        source_arc(start, end, center, power(start, center), cw, |fragment| {
            let actual = QualifiedFragment::validate(fragment, &mut words, &plan, TOKEN);
            if start == end || start == center || end == center || power(start, center) != power(end, center) {
                assert_eq!(actual.err().unwrap().code, ErrorCode::InternalInvariantViolation);
                return;
            }
            let actual = actual.unwrap();
            let PrimitiveFragment::Arc {
                circle,
                endpoints,
                direction,
            } = actual.fragment()
            else {
                panic!("源弧失去载体")
            };
            assert_eq!(matches!(direction, ArcDirection::Clockwise), cw);
            let numerator = circle
                .radius_squared
                .numerator()
                .magnitude()
                .limbs()
                .iter()
                .rev()
                .fold(0_u128, |value, &next| (value << 32) | u128::from(next));
            assert_eq!(numerator, power(start, center));
            assert_eq!(circle.radius_squared.denominator().limbs(), [1]);
            with_points([start, end, center], |[a, b, c]| {
                let mut predicates = SupportPredicates::new(&mut words, &plan, TOKEN).unwrap();
                for (first, second) in [(a, endpoints[0]), (b, endpoints[1])] {
                    assert_eq!(predicates.points(first, second, None).unwrap(), Equal);
                }
                assert_eq!(
                    predicates
                        .scalars(c.x.into(), (&QuadraticRef::rational(circle.h)).into())
                        .unwrap(),
                    Equal
                );
                assert_eq!(
                    predicates
                        .scalars(c.y.into(), (&QuadraticRef::rational(circle.k)).into())
                        .unwrap(),
                    Equal
                );
            });
            for &query in queries {
                with_points([query], |[query_point]| {
                    let expected = if query == start {
                        Start
                    } else if query == end {
                        End
                    } else if contains(start, end, center, query, cw, true) {
                        Interior
                    } else {
                        FragmentPointLocation::Outside
                    };
                    let located = actual
                        .locate_point(query_point, &mut words, &plan, TOKEN)
                        .unwrap();
                    let reversed = actual
                        .reversed()
                        .locate_point(query_point, &mut words, &plan, TOKEN)
                        .unwrap();
                    assert_eq!(located, expected, "{start:?} {end:?} {center:?} {query:?} {cw}");
                    assert_eq!(
                        reversed,
                        match expected {
                            Start => End,
                            End => Start,
                            location => location,
                        }
                    );
                    for open in [false, true] {
                        let includes = |location| {
                            if open {
                                location == Interior
                            } else {
                                location != FragmentPointLocation::Outside
                            }
                        };
                        assert_eq!(includes(located), contains(start, end, center, query, cw, open));
                        assert_eq!(includes(reversed), includes(located));
                        checked += 1;
                    }
                });
            }
        });
    }
    checked
}

#[test]
fn source_arc_s65_matches_independent_circle_and_global_angle_oracle() {
    let rays: Vec<_> = (-3..=3)
        .flat_map(|x| (-3..=3).map(move |y| [x, y]))
        .filter(|&p| p != ORIGIN)
        .collect();
    let shift = |[x, y]: P| [x + 101, y - 79];
    let queries = [rays.as_slice(), &[ORIGIN, [4, 4]]].concat();
    let shifted: Vec<_> = queries.iter().copied().map(shift).collect();
    let mut arrangements = 0;
    let mut queries_checked = 0;
    for &s in &rays {
        for &e in &rays {
            if s != e && power(s, ORIGIN) == power(e, ORIGIN) {
                queries_checked += exercise(s, e, ORIGIN, &queries);
                queries_checked += exercise(shift(s), shift(e), shift(ORIGIN), &shifted);
                arrangements += 2;
            }
        }
    }
    let (lo, hi) = (i64::from(i32::MIN), i64::from(i32::MAX));
    let center = [lo, lo];
    let m = hi - lo;
    let wide_query = [lo + 3 * m / 5, lo + 4 * m / 5];
    queries_checked += exercise(
        [hi, lo],
        [lo, hi],
        center,
        &[[hi, lo], [lo, hi], wide_query, ORIGIN, center],
    );
    queries_checked += exercise(
        [hi, hi - 1],
        [hi - 1, hi],
        center,
        &[[hi, hi - 1], [hi - 1, hi], center],
    );
    queries_checked += exercise([hi, 1], [lo + 1, -1], center, &[ORIGIN]);
    queries_checked += exercise([100_000_000, 0], [100_000_000, 1], ORIGIN, &[ORIGIN]);
    queries_checked += exercise(
        [1_000_000_000, 2_000_000_000],
        [2_000_000_000, 1_000_000_000],
        [-2_000_000_000, -2_000_000_000],
        &[[1_000_000_000, 2_000_000_000], ORIGIN],
    );
    for k in [1, 1_000_000, 1_000_000_000] {
        queries_checked += exercise(
            [k, k],
            [-k, k],
            ORIGIN,
            &[[k, k], [-k, k], [-k, -k], [k, -k], ORIGIN],
        );
    }
    for start in [ORIGIN, [1, 1]] {
        for end in [ORIGIN, [1, 1], [2, 2]] {
            queries_checked += exercise(start, end, ORIGIN, &[ORIGIN]);
        }
    }
    assert_eq!(arrangements, 480);
    assert_eq!(queries_checked, 96_100);
    println!("穷举及平移 {arrangements} 组，实际点成员比较 {queries_checked} 次");
}

#[test]
fn source_arc_rejects_untrusted_geometric_carrier() {
    let (lo, hi) = (i64::from(i32::MIN), i64::from(i32::MAX));
    let (start, end, center) = ([hi, hi - 1], [hi - 1, hi], [lo, lo]);
    let exact = power(start, center);
    let low = exact & u128::from(u64::MAX);
    let plan = quadratic_comparison_capacity(128).unwrap();
    let mut words = vec![0; plan.amplitude_layout().capacity()];
    for (s, e, c, radius) in [
        (start, end, center, low),
        (start, end, center, (2 << 64) + low),
        (start, end, center, (u128::from(u64::MAX) << 64) + low),
        (start, end, center, exact ^ 1),
        (start, end, center, 0),
        (end, end, center, exact),
        (center, end, center, exact),
        (start, center, center, exact),
        (start, end, [lo + 1, lo], exact),
        ([hi - 1, hi - 1], end, center, exact),
        (start, [hi - 1, hi - 1], center, exact),
    ] {
        source_arc(s, e, c, radius, false, |fragment| {
            assert_eq!(
                QualifiedFragment::validate(fragment, &mut words, &plan, TOKEN)
                    .err()
                    .unwrap()
                    .code,
                ErrorCode::InternalInvariantViolation
            );
        });
    }
    let collision_start = [hi, 1];
    source_arc(
        collision_start,
        [lo + 1, -1],
        center,
        power(collision_start, center),
        true,
        |fragment| assert!(QualifiedFragment::validate(fragment, &mut words, &plan, TOKEN).is_err()),
    );
    source_arc(start, end, center, exact, false, |fragment| {
        assert!(QualifiedFragment::validate(fragment, &mut words, &plan, TOKEN).is_ok())
    });
}
