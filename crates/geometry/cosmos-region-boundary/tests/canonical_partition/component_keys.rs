use super::oracle::{assert_arc, integral_point, with_partition};
use crate::{
    arrangement_components_fixture::TOKEN,
    circle,
    event_merge_support::{Spec, line},
    region_boundary_fixture::{extract, with_checked, with_shapes},
};
use cosmos_foundation::{CancellationState, ErrorCode};
use cosmos_intersection::ArcDirection::{Clockwise as CW, Counterclockwise as CCW};
use cosmos_region_boundary::{
    RegionBoundaryComponentKey, RegionBoundaryComponentKeys, RegionBoundaryComponentKeysStorage,
    RegionBoundaryWalkStarts, RegionBoundaryWalkStartsStorage,
    RegionComponentKind::{Exterior, Hole, Interior},
    build_region_boundary_component_keys, region_boundary_component_keys_capacity,
    region_boundary_walk_starts_capacity, select_region_boundary_walk_starts,
};
use core::cmp::Ordering::{self, Equal, Greater, Less};

type Starts<'a> = RegionBoundaryWalkStarts<'a, 'a, 'a, 'a, 'a, 'a, 'a, 'a, 'a, 'a, 'a, 'a, 'a>;
type Keys<'a> = RegionBoundaryComponentKeys<'a, 'a>;
type Key<'a> = RegionBoundaryComponentKey<'a, 'a>;
type Endpoints = [[i32; 2]; 2];

fn with_starts(
    checked: &cosmos_support_checker::CheckedArrangementRegion<'_, '_, '_, '_, '_, '_, '_>,
    check: impl FnOnce(&Starts<'_>),
) {
    extract(checked, |boundary| with_partition(boundary, |part| {
        let plan = region_boundary_walk_starts_capacity(part, TOKEN).unwrap();
        let mut output = vec![0; plan.output_layout().capacity()];
        let starts = select_region_boundary_walk_starts(part, RegionBoundaryWalkStartsStorage {
            output: &mut output,
            workspace: &mut vec![0; plan.workspace_layout().capacity()],
        }, TOKEN).unwrap();
        check(&starts);
    }));
}

pub(super) fn with_keys(
    checked: &cosmos_support_checker::CheckedArrangementRegion<'_, '_, '_, '_, '_, '_, '_>,
    check: impl FnOnce(&Keys<'_>),
) {
    with_starts(checked, |starts| {
        let plan = region_boundary_component_keys_capacity(starts, TOKEN).unwrap();
        let mut output = vec![u64::MAX; plan.output_layout().capacity()];
        let keys = build_region_boundary_component_keys(
            starts, RegionBoundaryComponentKeysStorage {
                output: &mut output,
                workspace: &mut vec![0; plan.workspace_layout().capacity()],
            }, TOKEN,
        ).unwrap();
        assert!(core::ptr::eq(keys.source_walk_starts(), starts));
        check(&keys);
    });
}

pub(super) fn check_keys<const N: usize>(
    shapes: [Spec; N],
    owners: [usize; N],
    check: impl FnOnce(&Keys<'_>),
) {
    with_shapes(shapes, owners, 0, |checked| with_keys(checked, check));
}

fn compare(left: &Key<'_>, right: &Key<'_>) -> Option<Ordering> {
    let layout = left.comparison_workspace_layout(right, TOKEN).unwrap();
    let mut workspace = vec![0; layout.capacity()];
    left.compare(right, &mut workspace, TOKEN).unwrap()
}

fn endpoints(key: &Key<'_>, edge: usize) -> Endpoints {
    let part = key.source_walk_starts().source_partition();
    part.edge(edge).unwrap().endpoints.map(|p| integral_point(part.point(p).unwrap()))
}

#[test]
fn tangent_hole_keys_follow_each_edge_and_survive_repartition() {
    let [a, b] = circle(0, 2, CCW);
    let [c, d] = circle(-1, 1, CW);
    let diagonal = line([1, -1, 0], [-3, -3], [3, 3]);
    check_keys([a, b, c, d], [0; 4], |left| {
        check_keys([d, a, diagonal, c, b], [0, 0, 1, 0, 0], |right| {
            assert_eq!(left.source_walk_starts().source_partition().piece_count(), 8);
            assert_eq!(right.source_walk_starts().source_partition().piece_count(), 10);
            for keys in [left, right] {
                let starts = keys.source_walk_starts();
                let part = starts.source_partition();
                let source = part.source_boundary();
                let interior = keys.component(source.interior_components().start).unwrap();
                let exterior = keys.component(source.exterior_component()).unwrap();
                let hole = keys.component(source.holes().start).unwrap();
                assert_eq!(keys.component_count(), 3);
                assert_eq!(interior.kind(), Interior);
                assert_eq!(exterior.kind(), Exterior);
                assert_eq!(hole.kind(), Hole);
                assert_eq!(interior.member_count(), 1);
                let walk = interior.member(0).unwrap();
                assert_eq!(part.walk(walk).unwrap().edges.len(), 4);
                assert_eq!(interior.member(1), None);
                for (key, owner, middle, rightmost, carrier, dir) in [
                    (&hole, source.holes().start, -2, 0, [-1, 0, 1], CW),
                    (&exterior, source.exterior_component(), -2, 2, [0, 0, 4], CCW),
                ] {
                    assert_eq!(key.member_count(), 2);
                    let point_order = [
                        [[middle, 0], [rightmost, 0]], [[rightmost, 0], [middle, 0]],
                    ];
                    for (position, expected) in point_order.into_iter().enumerate() {
                        let edge = key.member(position).unwrap();
                        assert_eq!(endpoints(key, edge), expected);
                        let record = part.edge(edge).unwrap();
                        assert_eq!(record.right_component, owner);
                        assert!(part.walk(walk).unwrap().edges.contains(&edge));
                        assert_arc(&record, carrier, dir);
                    }
                }
                assert_eq!(compare(&exterior, &hole), None);
            }
            for component in 0..left.component_count() {
                let reference = left.component(component).unwrap();
                let equivalent = right.component(component).unwrap();
                assert_eq!(compare(&reference, &equivalent), Some(Equal));
                assert_eq!(compare(&equivalent, &reference), Some(Equal));
            }
        });
    });
}

#[test]
fn interior_prefix_keeps_the_additional_walk_and_exterior_stays_equal() {
    let [a, b] = circle(0, 5, CCW);
    let [c, d] = circle(2, 1, CW);
    check_keys([a, b], [0; 2], |disk| {
        check_keys([d, a, c, b], [0; 4], |perforated| {
            let short = disk.component(1).unwrap();
            let long = perforated.component(1).unwrap();
            assert_eq!(short.member_count(), 1);
            assert_eq!(long.member_count(), 2);
            // 外圆心横坐标较小，两条完整外环在分量键中都排第一。
            for (key, position, carrier, radius, dir) in [
                (&short, 0, [0, 0, 25], [-5, 5], CCW),
                (&long, 0, [0, 0, 25], [-5, 5], CCW),
                (&long, 1, [2, 0, 1], [1, 3], CW),
            ] {
                let starts = key.source_walk_starts();
                let walk = key.member(position).unwrap();
                let part = starts.source_partition();
                assert_eq!(part.walk(walk).unwrap().edges.len(), 2);
                for (position, [from, to]) in [radius, [radius[1], radius[0]]].into_iter().enumerate() {
                    let edge = starts.edge_index(walk, position).unwrap();
                    assert_arc(&part.edge(edge).unwrap(), carrier, dir);
                    assert_eq!(endpoints(key, edge), [[from, 0], [to, 0]]);
                }
            }
            assert_eq!(compare(&short, &long), Some(Less));
            assert_eq!(compare(&long, &short), Some(Greater));
            assert_eq!(compare(&disk.component(0).unwrap(), &perforated.component(0).unwrap()), Some(Equal));
        });
    });
}

fn rectangle(bottom: i32) -> [Spec; 4] {
    [
        line([0, 1, -bottom], [1, bottom], [3, bottom]),
        line([1, 0, -3], [3, bottom], [3, 4]),
        line([0, 1, -4], [3, 4], [1, 4]),
        line([1, 0, -1], [1, 4], [1, bottom]),
    ]
}

#[test]
fn interior_compare_reads_past_equal_first_edge() {
    check_keys(rectangle(1), [0; 4], |lower| {
        check_keys(rectangle(2), [0; 4], |higher| {
            let left = lower.component(1).unwrap();
            let right = higher.component(1).unwrap();
            for (key, bottom) in [(&left, 1), (&right, 2)] {
                let walk = key.member(0).unwrap();
                let starts = key.source_walk_starts();
                let first = starts.edge_index(walk, 0).unwrap();
                let second = starts.edge_index(walk, 1).unwrap();
                assert_eq!(endpoints(key, first), [[3, 4], [1, 4]]);
                assert_eq!(endpoints(key, second), [[1, 4], [1, bottom]]);
            }
            assert_eq!(compare(&left, &right), Some(Less));
            assert_eq!(compare(&right, &left), Some(Greater));
            // 补集将水平载体按 C 排序，较低底边的 C 更大。
            assert_eq!(compare(&lower.component(0).unwrap(), &higher.component(0).unwrap()), Some(Greater));
        });
    });
}

#[test]
fn disjoint_interiors_keep_their_own_walk_and_match_across_local_numbers() {
    let [a, b] = circle(-3, 1, CCW);
    let [c, d] = circle(3, 1, CCW);
    check_keys([c, d, a, b], [0; 4], |pair| {
        let starts = pair.source_walk_starts();
        let part = starts.source_partition();
        let interiors = part.source_boundary().interior_components();
        assert_eq!(interiors.len(), 2);
        let mut groups = interiors.map(|component| {
            let key = pair.component(component).unwrap();
            assert_eq!(key.kind(), Interior);
            assert_eq!(key.member_count(), 1);
            let walk = key.member(0).unwrap();
            let record = part.walk(walk).unwrap();
            assert_eq!(record.left_component, component);
            assert_eq!(record.edges.len(), 2);
            let first = starts.edge_index(walk, 0).unwrap();
            let center = endpoints(&key, first)[0][0] + 1;
            assert!(matches!(center, -3 | 3));
            for (position, [from, to]) in [
                [center - 1, center + 1], [center + 1, center - 1],
            ].into_iter().enumerate() {
                let edge = starts.edge_index(walk, position).unwrap();
                let record = part.edge(edge).unwrap();
                assert_eq!(record.left_component, component);
                assert_arc(&record, [center, 0, 1], CCW);
                assert_eq!(endpoints(&key, edge), [[from, 0], [to, 0]]);
            }
            (component, center, key)
        });
        let (_, first_center, first_key) = groups.next().unwrap();
        let (second_id, second_center, second_key) = groups.next().unwrap();
        assert_ne!(first_center, second_center);
        check_keys(circle(second_center, 1, CCW), [0; 2], |single| {
            let source = single.source_walk_starts().source_partition().source_boundary();
            let interiors = source.interior_components();
            assert_eq!(interiors.len(), 1);
            assert_ne!(second_id, interiors.start);
            let same_disk = single.component(interiors.start).unwrap();
            assert_eq!(compare(&second_key, &same_disk), Some(Equal));
            assert_eq!(compare(&same_disk, &second_key), Some(Equal));
            let order = first_center.cmp(&second_center);
            assert_eq!(compare(&first_key, &same_disk), Some(order));
            assert_eq!(compare(&same_disk, &first_key), Some(order.reverse()));
        });
    });
}

#[test]
fn empty_exterior_and_short_buffers_preserve_reuse() {
    with_checked(&[], &[], 0, |checked| with_starts(checked, |starts| {
        let plan = region_boundary_component_keys_capacity(starts, TOKEN).unwrap();
        assert_eq!(plan.output_layout().capacity(), 2);
        assert_eq!(plan.workspace_layout().capacity(), 0);
        let mut output = [0; 2];
        let empty = build_region_boundary_component_keys(starts, RegionBoundaryComponentKeysStorage {
            output: &mut output, workspace: &mut [],
        }, TOKEN).unwrap();
        assert_eq!(empty.component_count(), 1);
        let empty_exterior = empty.component(0).unwrap();
        assert_eq!(empty_exterior.kind(), Exterior);
        assert_eq!(empty_exterior.member_count(), 0);
        assert_eq!(empty_exterior.member(0), None);
        assert!(empty.component(usize::MAX).is_none());
        assert_eq!(compare(&empty_exterior, &empty_exterior), Some(Equal));

        let [a, b] = circle(-3, 1, CCW);
        let [c, d] = circle(3, 1, CCW);
        with_shapes([c, d, a, b], [0; 4], 0, |checked| with_starts(checked, |starts| {
            let plan = region_boundary_component_keys_capacity(starts, TOKEN).unwrap();
            let slots = plan.output_layout().capacity();
            let words = plan.workspace_layout().capacity();
            assert_eq!(slots, 10);
            assert!(words > 0);
            let mut output = vec![u64::MAX; slots + 1];
            let mut workspace = vec![u32::MAX; words + 1];
            let state = CancellationState::new();
            state.request_cancel();
            for (out, work, cancel, code) in [
                (slots - 1, words, TOKEN, ErrorCode::RepresentationCapacityExceeded),
                (slots, words - 1, TOKEN, ErrorCode::RepresentationCapacityExceeded),
                (0, 0, state.token(), ErrorCode::Cancelled),
            ] {
                let error = build_region_boundary_component_keys(starts, RegionBoundaryComponentKeysStorage {
                    output: &mut output[..out], workspace: &mut workspace[..work],
                }, cancel).err().expect("失败不能封存分量键");
                assert_eq!(error.code, code);
                assert!(output.iter().all(|&slot| slot == u64::MAX));
                assert!(workspace.iter().all(|&word| word == u32::MAX));
            }
            let keys = build_region_boundary_component_keys(starts, RegionBoundaryComponentKeysStorage {
                output: &mut output, workspace: &mut workspace,
            }, TOKEN).unwrap();
            assert_eq!(workspace[words], u32::MAX);
            workspace.fill(u32::MAX);
            let exterior = keys.component(0).unwrap();
            assert_eq!(exterior.member_count(), 4);
            for (position, expected) in [
                [[-4, 0], [-2, 0]], [[-2, 0], [-4, 0]],
                [[2, 0], [4, 0]], [[4, 0], [2, 0]],
            ].into_iter().enumerate() {
                assert_eq!(endpoints(&exterior, exterior.member(position).unwrap()), expected);
            }
            assert_eq!(compare(&empty_exterior, &exterior), Some(Less));
            for (work, cancel, code) in [
                (words - 1, TOKEN, ErrorCode::RepresentationCapacityExceeded),
                (0, state.token(), ErrorCode::Cancelled),
            ] {
                let error = exterior.compare(&exterior, &mut workspace[..work], cancel).unwrap_err();
                assert_eq!(error.code, code);
                assert!(workspace.iter().all(|&word| word == u32::MAX));
            }
            assert_eq!(exterior.compare(&exterior, &mut workspace, TOKEN).unwrap(), Some(Equal));
            assert_eq!(output[slots], u64::MAX);
        }));
    }));
}
