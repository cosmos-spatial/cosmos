#[allow(dead_code)]
mod overlap_support;
use cosmos_foundation::CancellationToken;
use cosmos_intersection::*;
use overlap_support::{
    assert_point, line,
    segment::{
        common::{Input, assert_small},
        q, r,
    },
    with_points,
};

#[test]
fn horizontal_closed_intervals_match_integer_membership_and_maximal_components() {
    for a in -1..=2 {
        for b in -1..=2 {
            if a == b {
                continue;
            }
            for c in -1..=2 {
                for d in -1..=2 {
                    if c == d {
                        continue;
                    }
                    with_points(
                        [
                            r(a, 1),
                            r(3, 1),
                            r(b, 1),
                            r(3, 1),
                            r(c, 1),
                            r(3, 1),
                            r(d, 1),
                            r(3, 1),
                        ],
                        |points| {
                            let mut raw =
                                [Input::small(0, 1), Input::small(1, 1), Input::small(-3, 1)];
                            let cv = raw.each_mut().map(Input::view);
                            let result = {
                                let cap = same_carrier_overlap_capacity(2, 2).unwrap();
                                let mut work = vec![0; cap.workspace_layout().capacity()];
                                line(
                                    RationalLineInput {
                                        a: &cv[0],
                                        b: &cv[1],
                                        c: &cv[2],
                                    },
                                    points,
                                    &mut work,
                                    &cap,
                                    CancellationToken::empty(),
                                )
                                .unwrap()
                            };
                            // 七个整数/半整数样本足以区分输入整数端点诱导的每个区间和孤立点。
                            let samples: Vec<_> = (-2..=4)
                                .filter(|p| {
                                    (2 * a.min(b)..=2 * a.max(b)).contains(p)
                                        && (2 * c.min(d)..=2 * c.max(d)).contains(p)
                                })
                                .collect();
                            match (samples.first(), samples.last()) {
                                (None, None) => assert!(result.is_empty()),
                                (Some(lo), Some(hi)) if lo == hi => {
                                    assert_eq!(result.len(), 1);
                                    let OverlapComponent::Point(p) = result.get(0).unwrap() else {
                                        panic!("应为孤立点")
                                    };
                                    assert_point(*p, [r(*lo, 2), r(3, 1)]);
                                }
                                (Some(lo), Some(hi)) => {
                                    assert_eq!(result.len(), 1);
                                    let OverlapComponent::Segment(s) = result.get(0).unwrap()
                                    else {
                                        panic!("应为非零线段")
                                    };
                                    let [a, b] = s.endpoints();
                                    assert_point(a, [r(*lo, 2), r(3, 1)]);
                                    assert_point(b, [r(*hi, 2), r(3, 1)]);
                                    assert_small(s.line().a, 0, 1);
                                    assert_small(s.line().b, 1, 1);
                                    assert_small(s.line().c, -3, 1);
                                }
                                _ => unreachable!(),
                            }
                        },
                    );
                }
            }
        }
    }
}

#[test]
fn vertical_fractional_line_and_cross_domain_irrational_line_keep_exact_extrema() {
    with_points(
        [
            r(1, 2),
            r(-1, 3),
            r(1, 2),
            r(2, 3),
            r(1, 2),
            r(1, 3),
            r(1, 2),
            r(1, 1),
        ],
        |p| {
            let mut raw = [Input::small(1, 1), Input::small(0, 1), Input::small(-1, 2)];
            let cv = raw.each_mut().map(Input::view);
            let cap = same_carrier_overlap_capacity(2, 2).unwrap();
            let mut work = vec![0; cap.workspace_layout().capacity()];
            let result = line(
                RationalLineInput {
                    a: &cv[0],
                    b: &cv[1],
                    c: &cv[2],
                },
                p,
                &mut work,
                &cap,
                CancellationToken::empty(),
            )
            .unwrap();
            let OverlapComponent::Segment(s) = result.get(0).unwrap() else {
                panic!("应为非零垂直段")
            };
            assert_point(s.endpoints()[0], [r(1, 2), r(1, 3)]);
            assert_point(s.endpoints()[1], [r(1, 2), r(2, 3)]);
        },
    );
    let a = q((0, 1), true, (1, 2));
    let b = q((0, 1), true, (2, 3));
    with_points([r(0, 1), r(0, 1), b, b, a, a, r(1, 1), r(1, 1)], |p| {
        let mut raw = [Input::small(1, 1), Input::small(-1, 1), Input::small(0, 1)];
        let cv = raw.each_mut().map(Input::view);
        let cap = same_carrier_overlap_capacity(1, 2).unwrap();
        let mut work = vec![0; cap.workspace_layout().capacity()];
        let result = line(
            RationalLineInput {
                a: &cv[0],
                b: &cv[1],
                c: &cv[2],
            },
            p,
            &mut work,
            &cap,
            CancellationToken::empty(),
        )
        .unwrap();
        assert_eq!(result.len(), 1);
        let OverlapComponent::Segment(s) = result.get(0).unwrap() else {
            panic!("应为跨域端点线段")
        };
        assert_point(s.endpoints()[0], [a, a]);
        assert_point(s.endpoints()[1], [b, b]);
    });
}
