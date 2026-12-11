//! 在输入所有者存活期间调用实际单对入口；期望值由测试字面量独立给出。
#[path = "../overlap_support/mod.rs"]
#[allow(dead_code)]
mod overlap;

pub use overlap::assert_point;
pub use overlap::segment::common::assert_rational_pair;
use overlap::segment::common::{Input, small_inputs, view};
pub use overlap::segment::{Scalar, q, r};
use overlap::with_points;

use cosmos_foundation::{CancellationToken, ErrorCode};
use cosmos_intersection::*;

pub const TOKEN: CancellationToken<'static> = CancellationToken::empty();
pub const CCW: ArcDirection = ArcDirection::Counterclockwise;
pub const CW: ArcDirection = ArcDirection::Clockwise;

#[derive(Clone, Copy)]
pub enum Kind {
    Line,
    Arc(ArcDirection),
}

pub fn fragments<T>(
    carriers: [(i32, u32); 6],
    endpoints: [[Scalar; 2]; 4],
    kinds: [Kind; 2],
    run: impl FnOnce([PrimitiveFragment<'_, '_, '_>; 2]) -> T,
) -> T {
    let mut carrier_values = small_inputs(carriers);
    let carrier = carrier_values.each_mut().map(Input::view);
    let [[ax, ay], [bx, by], [cx, cy], [dx, dy]] = endpoints;
    with_points([ax, ay, bx, by, cx, cy, dx, dy], |points| {
        let inputs = core::array::from_fn(|i| {
            let [a, b, c] = [&carrier[3 * i], &carrier[3 * i + 1], &carrier[3 * i + 2]];
            let endpoints = [points[2 * i], points[2 * i + 1]];
            match kinds[i] {
                Kind::Line => PrimitiveFragment::Segment {
                    line: RationalLineInput { a, b, c },
                    endpoints,
                },
                Kind::Arc(direction) => PrimitiveFragment::Arc {
                    circle: RationalCircleInput {
                        h: a,
                        k: b,
                        radius_squared: c,
                    },
                    endpoints,
                    direction,
                },
            }
        });
        run(inputs)
    })
}

pub const fn p(x: i32, y: i32) -> [Scalar; 2] {
    use overlap::segment::Scalar;
    [
        Scalar {
            center: (x, 1),
            radical: None,
        },
        Scalar {
            center: (y, 1),
            radical: None,
        },
    ]
}

pub fn with_intersection(
    operands: [PrimitiveFragment<'_, '_, '_>; 2],
    check: impl Fn(&FragmentIntersection<'_, '_, '_, '_>),
) {
    let [first, second] = operands;
    let capacity = fragment_pair_capacity(first, second, 12, 12).unwrap();
    let work_len = capacity.workspace_layout().capacity();
    let out_len = capacity.output_layout().capacity();
    let predicate_len = capacity.predicate_workspace_layout().capacity();
    for [a, b] in [operands, [second, first]] {
        let mut work = vec![u32::MAX; work_len];
        let mut out = vec![u32::MAX; out_len];
        let result =
            fragment_pair_intersection(a, b, &mut work, &mut out, &capacity, TOKEN).unwrap();
        // 直接重写工作区，结果读取只依赖于实际的输入或输出。
        work.fill(0);
        check(&result);
        assert!(result.get(result.len()).is_none());
        let exists =
            fragments_intersect(a, b, &mut vec![u32::MAX; predicate_len], &capacity, TOKEN)
                .unwrap();
        assert_eq!(exists, !result.is_empty());
    }
}

pub fn constructed_points(result: &FragmentIntersection<'_, '_, '_, '_>, expected: &[[Scalar; 2]]) {
    assert_eq!(result.len(), expected.len());
    let mut found = vec![false; expected.len()];
    for index in 0..result.len() {
        let Some(FragmentIntersectionComponent::Point(FragmentIntersectionPoint::Constructed(
            point,
        ))) = result.get(index)
        else {
            panic!("异载体交集应返回构造点");
        };
        let (x, y) = (view(point.x()), view(point.y()));
        let matches: Vec<_> = expected
            .iter()
            .enumerate()
            .filter_map(|(i, &[a, b])| {
                let equal = with_points([a, b, a, b, a, b, a, b], |points| {
                    use overlap::segment::common::compare;
                    use std::cmp::Ordering::Equal;
                    compare(&x, points[0].x, 256) == Equal && compare(&y, points[0].y, 256) == Equal
                });
                equal.then_some(i)
            })
            .collect();
        assert_eq!(matches.len(), 1, "每个实际点匹配唯一的手算点");
        assert!(
            !core::mem::replace(&mut found[matches[0]], true),
            "候选不得重复"
        );
    }
    assert!(found.iter().all(|hit| *hit));
}

pub fn both_fail(
    [a, b]: [PrimitiveFragment<'_, '_, '_>; 2],
    capacity: &FragmentPairCapacity,
    cancel: CancellationToken<'_>,
    code: ErrorCode,
) {
    let mut scratch = vec![0; capacity.predicate_workspace_layout().capacity()];
    let mut output = vec![0; capacity.output_layout().capacity()];
    for (a, b) in [(a, b), (b, a)] {
        let result = fragment_pair_intersection(a, b, &mut scratch, &mut output, capacity, cancel);
        assert_eq!(result.err().unwrap().code, code);
        let exists = fragments_intersect(a, b, &mut scratch, capacity, cancel);
        assert_eq!(exists.err().unwrap().code, code);
    }
}
