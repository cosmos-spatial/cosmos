#[allow(dead_code)]
mod arrangement_components_fixture;
#[allow(dead_code)]
mod canonical_support_fixture;
#[allow(dead_code)]
mod event_merge_support;
#[allow(dead_code)]
mod fragment_candidates_support;

use ArcDirection::{Clockwise as CW, Counterclockwise as CCW};
use SourceDirection::{Forward, Reverse};
use arrangement_components_fixture::with_components;
use canonical_support_fixture::with_complete;
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode};
use cosmos_intersection::*;
use event_merge_support::{arc, assert_vertex, each_open, fragments, line, line_points, r};
use event_merge_support::overlap::segment::q;

const TOKEN: CancellationToken<'static> = CancellationToken::empty();

fn with_rotation(
    complete: &CompleteEventMerge<'_, '_, '_, '_, '_>,
    check: impl FnOnce(&ArrangementRotation<'_, '_, '_, '_>),
) {
    with_plan(complete.plan_arrangement_rotation(TOKEN).unwrap(), check);
}

fn with_plan(
    plan: ArrangementRotationPlan<'_, '_, '_, '_>,
    check: impl FnOnce(&ArrangementRotation<'_, '_, '_, '_>),
) {
    let capacity = plan.capacity();
    let mut vertex_offsets = vec![usize::MAX; capacity.vertex_offset_slots()];
    let mut outgoing = vec![usize::MAX; capacity.half_edge_slots()];
    let mut left_next = vec![usize::MAX; capacity.half_edge_slots()];
    let mut workspace = vec![u32::MAX; capacity.workspace_layout().capacity()];
    let rotation = plan.run(ArrangementRotationStorage {
        vertex_offsets: &mut vertex_offsets,
        outgoing: &mut outgoing,
        left_next: &mut left_next,
        workspace: &mut workspace,
    }, TOKEN).unwrap();
    workspace.fill(0);
    assert_structure(&rotation);
    check(&rotation);
}

/// 从读取端核对双向关联及周期置换，几何顺序另用具名图形的已知环序断言。
fn assert_structure(rotation: &ArrangementRotation<'_, '_, '_, '_>) {
    let count = rotation.half_edge_count();
    assert_eq!(count, 2 * rotation.events().edge_count());
    let mut outgoing_seen = vec![false; count];
    for vertex in 0..rotation.events().point_count() {
        for &index in rotation.outgoing(vertex).unwrap() {
            let half = rotation.half_edge(index).unwrap();
            assert_eq!(half.endpoints[0], vertex);
            assert!(!outgoing_seen[index], "出边关联必须唯一");
            outgoing_seen[index] = true;
            let twin = rotation.half_edge(half.twin).unwrap();
            assert_eq!(twin.endpoints, [half.endpoints[1], half.endpoints[0]]);
            assert_eq!(twin.twin, index);
            assert_eq!(twin.event_edge, half.event_edge);
            assert_ne!(twin.direction, half.direction);
            let next = rotation.half_edge(half.left_next).unwrap();
            assert_eq!(next.endpoints[0], half.endpoints[1]);
        }
    }
    assert!(outgoing_seen.into_iter().all(|seen| seen));
    let mut cycle_seen = vec![false; count];
    for start in 0..count {
        if cycle_seen[start] {
            continue;
        }
        let cycle = rotation.boundary_cycle(start).unwrap().take(count + 1).collect::<Vec<_>>();
        assert_eq!(cycle.first(), Some(&start));
        assert_eq!(rotation.half_edge(*cycle.last().unwrap()).unwrap().left_next, start);
        for index in cycle {
            assert!(!cycle_seen[index], "周期不得重复半边或进入另一周期");
            cycle_seen[index] = true;
        }
    }
    assert!(rotation.outgoing(rotation.events().point_count()).is_none());
    assert!(rotation.half_edge(count).is_none());
    assert!(rotation.boundary_cycle(count).is_none());
    assert!(rotation.sources(count).is_none());
}

#[test]
fn triangle_with_spur_walks_left_and_keeps_retraced_sources() {
    fragments([
        line([0, 1, 0], [0, 0], [3, 0]),
        line([1, 1, -3], [3, 0], [0, 3]),
        line([-1, 0, 0], [0, 3], [0, 0]),
        line([0, -7, 0], [3, 0], [0, 0]),
        line([0, 4, 0], [0, 0], [-1, 0]),
    ], |input| {
        let contours = [
            ContourInput { fragments: &input[..3], closure: ContourClosure::Closed },
            ContourInput { fragments: &input[3..4], closure: ContourClosure::Open },
            ContourInput { fragments: &input[4..], closure: ContourClosure::Open },
        ];
        with_complete(&contours, |complete| with_rotation(complete, |rotation| {
            let [spur, corner, north, east] = [0, 1, 2, 3];
            assert_eq!(rotation.half_edge_count(), 8);
            let outgoing = rotation.outgoing(corner).unwrap();
            let destinations = outgoing.iter()
                .map(|&index| rotation.half_edge(index).unwrap().endpoints[1]).collect::<Vec<_>>();
            assert_eq!(destinations, [east, north, spur]);
            let edge = outgoing[0];
            let twin = rotation.half_edge(edge).unwrap().twin;
            for (index, expected) in [
                (edge, [(0, Forward), (3, Reverse)]),
                (twin, [(0, Reverse), (3, Forward)]),
            ] {
                let mut sources = rotation.sources(index).unwrap().collect::<Vec<_>>();
                sources.sort_unstable_by_key(|(source, _)| *source);
                assert_eq!(sources, expected);
            }
            let triangle_source = rotation.events().source(0).unwrap();
            assert_eq!((triangle_source.contour(), triangle_source.fragment_index()), (0, 0));
            assert_eq!((triangle_source.previous(), triangle_source.next()), (Some(2), Some(1)));
            let ends = |start| rotation.boundary_cycle(start).unwrap()
                .take(9).map(|index| rotation.half_edge(index).unwrap().endpoints[1]).collect::<Vec<_>>();
            assert_eq!(ends(edge), [east, north, corner]);
            assert_eq!(ends(twin), [corner, spur, corner, north, east]);
        }));
    });
}

#[test]
fn tangent_germs_sort_signed_curvature_across_the_positive_x_cut() {
    fragments([
        arc([0, 1, 1], [0, 0], [1, 1], CCW),
        arc([0, -2, 4], [0, 0], [2, -2], CW),
        line([0, -3, 0], [0, 0], [3, 0]),
        arc([0, 2, 4], [0, 0], [2, 2], CCW),
        arc([0, -1, 1], [0, 0], [1, -1], CW),
        line([-2, 0, 0], [0, 3], [0, 0]),
        line([0, 5, 0], [0, 0], [-2, 0]),
    ], |input| {
        with_complete(&each_open(&input), |complete| with_rotation(complete, |rotation| {
            // 正 x 共切组按 −1、−1/2、0、1/2、1 分组，随后为北、西。
            let ring = rotation.outgoing(1).unwrap();
            assert_eq!(rotation.half_edge_count(), 14);
            let sources = ring.iter().map(|&index| {
                let source = rotation.sources(index).unwrap().collect::<Vec<_>>();
                assert_eq!(source.len(), 1);
                source[0]
            }).collect::<Vec<_>>();
            assert_eq!(sources, [
                (4, Forward), (1, Forward), (2, Forward), (3, Forward),
                (0, Forward), (5, Reverse), (6, Forward),
            ]);
            for &index in ring {
                assert_eq!(rotation.boundary_cycle(index).unwrap().take(15).count(), 14);
            }
        }));
    });
}

#[test]
fn oblique_algebraic_intersections_sort_two_circles_and_their_radical_axis() {
    fragments([
        arc([0, 0, 5], [-1, -2], [1, 2], CCW),
        arc([0, 0, 5], [1, 2], [-1, -2], CCW),
        arc([2, 1, 5], [0, 0], [4, 2], CCW),
        arc([2, 1, 5], [4, 2], [0, 0], CCW),
        line_points([(4, 1), (2, 1), (-5, 1)], [r(0, 1), r(5, 2)], [r(2, 1), r(-3, 2)]),
    ], |input| {
        with_complete(&each_open(&input), |complete| with_rotation(complete, |rotation| {
            assert_eq!(rotation.events().point_count(), 8);
            for (vertex, positive_x, expected) in [
                (3, false, [(1, Reverse), (2, Reverse), (0, Forward), (1, Forward), (2, Forward), (0, Reverse)]),
                (5, true, [(0, Forward), (2, Reverse), (1, Reverse), (0, Reverse), (2, Forward), (1, Forward)]),
            ] {
                assert_vertex(rotation.events(), vertex, [
                    q((1, 1), positive_x, (3, 4)),
                    q((1, 2), !positive_x, (3, 1)),
                ]);
                let sources = rotation.outgoing(vertex).unwrap().iter().map(|&index| {
                    let mut sources = rotation.sources(index).unwrap();
                    let (source, direction) = sources.next().unwrap();
                    assert!(sources.next().is_none());
                    // 将同圆的两个原始片段编号分组，保留每条半边的相对方向。
                    (source / 2, direction)
                }).collect::<Vec<_>>();
                assert_eq!(sources, expected);
            }
        }));
    });
}

#[test]
fn planned_rotation_covers_constructed_radicand_wider_than_input() {
    fragments([
        arc([0, 0, 1], [0, 1], [0, -1], CCW),
        arc([0, 0, 1], [0, -1], [0, 1], CCW),
        line_points([(0, 1), (4096, 1), (-1, 1)], [r(-2, 1), r(1, 4096)], [r(2, 1), r(1, 4096)]),
    ], |input| {
        with_complete(&each_open(&input), |complete| {
            let plan = complete.plan_arrangement_rotation(TOKEN).unwrap();
            // L=25，F=207，M=3534，W=7071，布局包含 10×7+18×111+8×221 个字。
            assert_eq!(plan.capacity().workspace_layout().capacity(), 3836);
            with_plan(plan, |rotation| {
                let skeleton = rotation.arrangement_components_capacity().unwrap();
                // H=16 时，圆极值保留 2H+1，既有根式的 25 位并非骨架的全部需求。
                assert_eq!(skeleton.comparison_capacity().input_max_bits(), 33);
                assert_eq!(rotation.events().point_count(), 6);
                for (vertex, positive) in [(1, false), (4, true)] {
                    // x = ±√(1−2⁻²⁴)，根内分母 25 位，原输入最多 13 位。
                    assert_vertex(rotation.events(), vertex, [
                        q((0, 1), positive, (16777215, 16777216)), r(1, 4096),
                    ]);
                    assert_eq!(rotation.outgoing(vertex).unwrap().len(), 4);
                }
                with_components(rotation, [0; 3], TOKEN, |result| {
                    assert_eq!(result.vertex_count(), 8);
                    assert_eq!(result.components().len(), 1);
                }).unwrap();
            });
        });
    });
}

#[test]
fn planned_line_rotation_shares_constructed_width_with_components() {
    fragments([
        line([65535, -1, 0], [-1, -65535], [1, 65535]),
        line([65534, 1, -1], [-1, 65535], [1, -65533]),
    ], |input| {
        with_complete(&each_open(&input), |complete| {
            let legacy = complete.arrangement_rotation_capacity().unwrap();
            let plan = complete.plan_arrangement_rotation(TOKEN).unwrap();
            let exact = plan.capacity();
            // 交点分母为 131069（17 位），比原片及其位宽许可多一位。
            // M=304、W=611，所以需要 18×10+8×20 个字。
            assert_eq!(exact.workspace_layout().capacity(), 340);
            assert!(legacy.workspace_layout().capacity() > exact.workspace_layout().capacity());
            assert_eq!(exact.vertex_offset_slots(), legacy.vertex_offset_slots());
            assert_eq!(exact.half_edge_slots(), legacy.half_edge_slots());
            let mut offsets = vec![usize::MAX; legacy.vertex_offset_slots()];
            let mut outgoing = vec![usize::MAX; legacy.half_edge_slots()];
            let mut next = vec![usize::MAX; legacy.half_edge_slots()];
            let mut workspace = vec![u32::MAX; legacy.workspace_layout().capacity()];
            let conservative = complete.arrangement_rotation(ArrangementRotationStorage {
                vertex_offsets: &mut offsets, outgoing: &mut outgoing,
                left_next: &mut next, workspace: &mut workspace,
            }, TOKEN).unwrap();
            assert_eq!(conservative.arrangement_components_capacity().unwrap().workspace_layout().capacity(),
                legacy.workspace_layout().capacity());
            with_plan(plan, |rotation| {
                let skeleton = rotation.arrangement_components_capacity().unwrap();
                assert_eq!(skeleton.comparison_capacity().input_max_bits(), 17);
                assert_eq!(skeleton.workspace_layout().capacity(), 340);
                assert_vertex(rotation.events(), 2, [r(1, 131069), r(65535, 131069)]);
                assert_eq!(rotation.outgoing(2).unwrap().len(), 4);
                for vertex in 0..rotation.events().point_count() {
                    assert_eq!(rotation.outgoing(vertex), conservative.outgoing(vertex));
                }
                for half in 0..rotation.half_edge_count() {
                    assert_eq!(rotation.half_edge(half).unwrap().left_next,
                        conservative.half_edge(half).unwrap().left_next);
                }
                with_components(rotation, [0; 3], TOKEN, |result| {
                    assert_eq!(result.vertex_count(), 5);
                    assert_eq!(result.components().len(), 1);
                    assert_eq!(result.outgoing(2).unwrap().count(), 4);
                }).unwrap();
            });
        });
    });
}

#[test]
fn empty_short_slots_and_cancellation_are_checked_before_exposure() {
    with_complete(&[], |complete| {
        with_rotation(complete, |rotation| assert_eq!(rotation.half_edge_count(), 0));
    });
    fragments([arc([0, 0, 1], [1, 0], [-1, 0], CCW)], |input| {
        with_complete(&each_open(&input), |complete| {
            let valid_plan = complete.plan_arrangement_rotation(TOKEN).unwrap();
            let cap = valid_plan.capacity();
            let n = cap.half_edge_slots();
            let v = cap.vertex_offset_slots();
            let w = cap.workspace_layout().capacity();
            let mut offsets = vec![usize::MAX; v];
            let mut outgoing = vec![usize::MAX; n];
            let mut successors = vec![usize::MAX; n];
            let mut work = vec![u32::MAX; w];
            let state = CancellationState::new();
            state.request_cancel();
            assert_eq!(complete.plan_arrangement_rotation(state.token()).err().unwrap().code, ErrorCode::Cancelled);
            for (short, token, expected) in [
                (0, TOKEN, ErrorCode::InternalInvariantViolation),
                (1, TOKEN, ErrorCode::InternalInvariantViolation),
                (2, TOKEN, ErrorCode::InternalInvariantViolation),
                (3, TOKEN, ErrorCode::InternalInvariantViolation),
                (3, state.token(), ErrorCode::Cancelled),
            ] {
                let plan = complete.plan_arrangement_rotation(TOKEN).unwrap();
                let result = plan.run(ArrangementRotationStorage {
                    vertex_offsets: &mut offsets[..v - usize::from(short == 0)],
                    outgoing: &mut outgoing[..n - usize::from(short == 1)],
                    left_next: &mut successors[..n - usize::from(short == 2)],
                    workspace: &mut work[..w - usize::from(short == 3)],
                }, token);
                assert_eq!(result.err().unwrap().code, expected);
                assert!(offsets.iter().chain(&outgoing).chain(&successors).all(|&x| x == usize::MAX));
                assert!(work.iter().all(|&x| x == u32::MAX));
            }
            let valid = valid_plan.run(ArrangementRotationStorage {
                vertex_offsets: &mut offsets,
                outgoing: &mut outgoing,
                left_next: &mut successors,
                workspace: &mut work,
            }, TOKEN).unwrap();
            assert_structure(&valid);
            assert_eq!(valid.boundary_cycle(0).unwrap().take(3).collect::<Vec<_>>(), [0, 1]);
        });
    });
}
