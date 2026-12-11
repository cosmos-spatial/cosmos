#[allow(dead_code)]
mod event_merge_support;

use cosmos_intersection::{
    PointPosition::{End, Interior, Start},
    SourceDirection::{Forward as F, Reverse as R},
};
use event_merge_support::*;

#[test]
fn projective_line_groups_preserve_support_and_sources() {
    // 源 2 将源 0 的三个直线系数同乘 −3/2，遍历方向相反。
    // 源 1 平行异截距；源 3 通过 (0,2) 并在 (3/2,3) 穿过源 1。
    fragments(
        [
            line([2, 3, -6], [0, 2], [3, 0]),
            line([2, 3, -12], [0, 4], [6, 0]),
            rational_line([(-3, 1), (-9, 2), (9, 1)], [3, 0], [0, 2]),
            line([2, -3, 6], [0, 2], [3, 4]),
        ],
        |fragments| {
            merge(
                &each_open(&fragments),
                &[[0, 3], [1, 3], [2, 1]],
                |result| {
                    let vertices = [
                        p([0, 2]),
                        p([0, 4]),
                        [r(3, 2), r(3, 1)],
                        p([3, 0]),
                        p([3, 4]),
                        p([6, 0]),
                    ];
                    assert_eq!(result.point_count(), vertices.len());
                    for (index, expected) in vertices.into_iter().enumerate() {
                        assert_vertex(result, index, expected);
                    }
                    assert_eq!(result.edge_count(), 5);
                    assert_eq!(coverage(result, 0, 3, 0), [(0, F), (2, R)]);
                    assert_eq!(coverage(result, 1, 2, 1), [(1, F)]);
                    assert_eq!(coverage(result, 2, 5, 1), [(1, F)]);
                    assert_eq!(coverage(result, 0, 2, 3), [(3, F)]);
                    assert_eq!(coverage(result, 2, 4, 3), [(3, F)]);
                    assert_eq!(point_sources(result, 0), [(0, Start), (2, End), (3, Start)]);
                    assert_eq!(point_sources(result, 2), [(1, Interior), (3, Interior)]);
                    assert_eq!(point_sources(result, 3), [(0, End), (2, Start)]);
                },
            );
        },
    );

    // 两线的 x 端点坐标相同，载体只由归一化的 c/b 区分。
    fragments(
        [
            line([0, 2, -20], [0, 10], [4, 10]),
            line([0, -3, 33], [4, 11], [0, 11]),
        ],
        |fragments| {
            merge(&each_open(&fragments), &[[0, 1]], |result| {
                let vertices = [[0, 10], [0, 11], [4, 10], [4, 11]];
                assert_eq!(result.point_count(), vertices.len());
                for (index, expected) in vertices.into_iter().enumerate() {
                    assert_vertex(result, index, p(expected));
                }
                assert_eq!(result.edge_count(), 2);
                assert_eq!(coverage(result, 0, 2, 0), [(0, F)]);
                assert_eq!(coverage(result, 1, 3, 1), [(1, R)]);
                assert_eq!(point_sources(result, 1), [(1, End)]);
                assert_eq!(point_sources(result, 2), [(0, End)]);
            });
        },
    );
}
