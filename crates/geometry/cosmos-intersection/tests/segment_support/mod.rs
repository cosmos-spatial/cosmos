//! 片段测试的字面输入和受检二次视图，只在测试侧拥有 Vec。
#[path = "../support/mod.rs"]
#[allow(dead_code)]
pub mod common;
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::*;
use cosmos_numeric::{QuadraticBranch, QuadraticRef, rational_square_capacity};
use common::Input;

#[derive(Clone, Copy)]
pub struct Scalar {
    pub center: (i32, u32),
    pub radical: Option<(bool, (i32, u32))>,
}
pub fn r(n: i32, d: u32) -> Scalar {
    Scalar {
        center: (n, d),
        radical: None,
    }
}
pub fn q(a: (i32, u32), positive: bool, b: (i32, u32)) -> Scalar {
    Scalar {
        center: a,
        radical: Some((positive, b)),
    }
}
pub fn checked<'a, 'n, 'd>(
    a: &'a cosmos_numeric::RationalRef<'n, 'd>,
    b: &'a cosmos_numeric::RationalRef<'n, 'd>,
    spec: Scalar,
) -> QuadraticRef<'a, 'n, 'd> {
    match spec.radical {
        None => QuadraticRef::rational(a),
        Some((positive, _)) => {
            let (s, r, c) = rational_square_capacity(b).unwrap();
            QuadraticRef::irrational(
                a,
                if positive {
                    QuadraticBranch::Positive
                } else {
                    QuadraticBranch::Negative
                },
                b,
                &mut vec![0; s.limb_capacity()],
                &mut vec![0; r.limb_capacity()],
                &mut vec![0; c.limb_capacity()],
                &s,
                &r,
                &c,
                CancellationToken::empty(),
            )
            .unwrap()
        }
    }
}

/// 对两个完整点做无序一一匹配；每个期望点恰出现一次，并保持同点x/y绑定。
pub fn assert_two_points_unordered(points: &CandidatePoints<'_>, expected: [[Scalar; 2]; 2]) {
    assert_eq!(points.len(), 2);
    let mut matched_actual = [0; 2];
    for expected_point in expected {
        let mut raw_centers = expected_point.map(|s| Input::small(s.center.0, s.center.1));
        let mut raw_roots = expected_point.map(|s| {
            let b = s.radical.map(|s| s.1).unwrap_or((0, 1));
            Input::small(b.0, b.1)
        });
        let centers = raw_centers.each_mut().map(Input::view);
        let roots = raw_roots.each_mut().map(Input::view);
        let x = checked(&centers[0], &roots[0], expected_point[0]);
        let y = checked(&centers[1], &roots[1], expected_point[1]);
        let mut matches = 0;
        for (index, actual_matches) in matched_actual.iter_mut().enumerate() {
            let actual = points.get(index).unwrap();
            if common::compare(&common::view(actual.x()), &x, 1024) == core::cmp::Ordering::Equal
                && common::compare(&common::view(actual.y()), &y, 1024)
                    == core::cmp::Ordering::Equal
            {
                matches += 1;
                *actual_matches += 1;
            }
        }
        assert_eq!(matches, 1);
    }
    assert_eq!(matched_actual, [1, 1]);
}

pub fn run<'o>(
    carriers: [(i32, u32); 6],
    endpoints: [Scalar; 8],
    direction: ArcDirection,
    work: &mut [u32],
    output: &'o mut [u32],
    capacity: &SegmentArcCapacity,
    cancel: CancellationToken<'_>,
) -> Result<CandidatePoints<'o>> {
    let mut raw_carriers = common::small_inputs(carriers);
    let cv = raw_carriers.each_mut().map(Input::view);
    let mut raw_centers = endpoints.map(|s| Input::small(s.center.0, s.center.1));
    let mut raw_roots = endpoints.map(|s| {
        let b = s.radical.map(|s| s.1).unwrap_or((0, 1));
        Input::small(b.0, b.1)
    });
    let centers = raw_centers.each_mut().map(Input::view);
    let roots = raw_roots.each_mut().map(Input::view);
    let values: [_; 8] = core::array::from_fn(|i| checked(&centers[i], &roots[i], endpoints[i]));
    segment_arc_intersections(
        SegmentArcInput {
            carriers: LineCircleInput {
                a: &cv[0],
                b: &cv[1],
                c: &cv[2],
                h: &cv[3],
                k: &cv[4],
                radius_squared: &cv[5],
            },
            segment_start: PointInput {
                x: &values[0],
                y: &values[1],
            },
            segment_end: PointInput {
                x: &values[2],
                y: &values[3],
            },
            arc_start: PointInput {
                x: &values[4],
                y: &values[5],
            },
            arc_end: PointInput {
                x: &values[6],
                y: &values[7],
            },
            direction,
        },
        work,
        output,
        capacity,
        cancel,
    )
}

pub const UNIT_DIAGONAL: [(i32, u32); 6] = [(1, 1), (-1, 1), (0, 1), (0, 1), (0, 1), (1, 1)];
pub fn first_quadrant() -> [Scalar; 8] {
    [
        r(0, 1),
        r(0, 1),
        r(1, 1),
        r(1, 1),
        r(1, 1),
        r(0, 1),
        r(0, 1),
        r(1, 1),
    ]
}
