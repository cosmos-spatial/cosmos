//! 同载体测试借字面拥有值构造输入；回调结果不得逃出底层值寿命。
#[path = "../segment_support/mod.rs"]
#[allow(dead_code)]
pub mod segment;
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::*;
use segment::{Scalar, checked, common::Input};

pub fn with_points<T>(specs: [Scalar; 8], f: impl FnOnce([PointInput<'_, '_, '_>; 4]) -> T) -> T {
    let mut raw_centers = specs.map(|s| Input::small(s.center.0, s.center.1));
    let mut raw_roots = specs.map(|s| {
        let b = s.radical.map(|s| s.1).unwrap_or((0, 1));
        Input::small(b.0, b.1)
    });
    let centers = raw_centers.each_mut().map(Input::view);
    let roots = raw_roots.each_mut().map(Input::view);
    let values: [_; 8] = core::array::from_fn(|i| checked(&centers[i], &roots[i], specs[i]));
    f(core::array::from_fn(|i| PointInput {
        x: &values[2 * i],
        y: &values[2 * i + 1],
    }))
}
pub fn circle<'a, 'n, 'd>(
    carrier: RationalCircleInput<'a, 'n, 'd>,
    points: [PointInput<'a, 'n, 'd>; 4],
    directions: [ArcDirection; 2],
    work: &mut [u32],
    capacity: &SameCarrierOverlapCapacity,
    token: CancellationToken<'_>,
) -> Result<OverlapComponents<'a, 'n, 'd>> {
    same_circle_arcs_overlap(
        SameCircleArcsInput {
            circle: carrier,
            first: [points[0], points[1]],
            first_direction: directions[0],
            second: [points[2], points[3]],
            second_direction: directions[1],
        },
        work,
        capacity,
        token,
    )
}
pub fn line<'a, 'n, 'd>(
    carrier: RationalLineInput<'a, 'n, 'd>,
    points: [PointInput<'a, 'n, 'd>; 4],
    work: &mut [u32],
    capacity: &SameCarrierOverlapCapacity,
    token: CancellationToken<'_>,
) -> Result<OverlapComponents<'a, 'n, 'd>> {
    same_line_segments_overlap(
        SameLineSegmentsInput {
            line: carrier,
            first: [points[0], points[1]],
            second: [points[2], points[3]],
        },
        work,
        capacity,
        token,
    )
}
pub fn assert_point(actual: PointInput<'_, '_, '_>, expected: [Scalar; 2]) {
    with_points(
        [
            expected[0],
            expected[1],
            expected[0],
            expected[1],
            expected[0],
            expected[1],
            expected[0],
            expected[1],
        ],
        |p| {
            assert_eq!(
                segment::common::compare(actual.x, p[0].x, 256),
                core::cmp::Ordering::Equal
            );
            assert_eq!(
                segment::common::compare(actual.y, p[0].y, 256),
                core::cmp::Ordering::Equal
            );
        },
    );
}
