mod segment_support;
use cosmos_foundation::CancellationToken;
use cosmos_intersection::*;
use segment_support::common::assert_radical;
use segment_support::{r, run};

#[test]
fn translated_circle_lower_half_order_long_arcs_and_complement_keep_the_correct_root() {
    let capacity = segment_arc_capacity(2, 3).unwrap();
    let mut work = vec![0; capacity.workspace_layout().capacity()];
    let mut output = vec![0; capacity.output_layout().capacity()];
    // 整例平移到圆心(2,3)：直线 x−y+1=0，根为(2±√(1/2),3±√(1/2))。
    // 所有线段都覆盖两个根；改变方向须实际交换选中的点，而非仅改变计数。
    for (start, end, ccw_positive) in [
        ((1, 0), (0, 1), true),
        ((-1, 0), (0, -1), false),
        ((0, 1), (0, -1), false),
    ] {
        for (direction, positive) in [
            (ArcDirection::Counterclockwise, ccw_positive),
            (ArcDirection::Clockwise, !ccw_positive),
        ] {
            let endpoints = [
                r(1, 1),
                r(2, 1),
                r(3, 1),
                r(4, 1),
                r(2 + start.0, 1),
                r(3 + start.1, 1),
                r(2 + end.0, 1),
                r(3 + end.1, 1),
            ];
            let result = run(
                [(1, 1), (-1, 1), (1, 1), (2, 1), (3, 1), (1, 1)],
                endpoints,
                direction,
                &mut work,
                &mut output,
                &capacity,
                CancellationToken::empty(),
            )
            .unwrap();
            assert_eq!(result.len(), 1);
            assert_radical(result.get(0).unwrap().x(), (2, 1), positive, (1, 2));
            assert_radical(result.get(0).unwrap().y(), (3, 1), positive, (1, 2));
        }
    }
}
