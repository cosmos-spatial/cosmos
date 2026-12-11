use super::oracle::{assert_arc, integral_point, with_partition};
use crate::{
    annulus, circle,
    arrangement_components_fixture::TOKEN,
    event_merge_support::line,
    region_boundary_fixture::{extract, with_checked, with_shapes},
};
use cosmos_foundation::{CancellationState, ErrorCode};
use cosmos_intersection::ArcDirection::{Clockwise as CW, Counterclockwise as CCW};
use cosmos_region_boundary::{
    CanonicalRegionBoundary, RegionBoundaryWalkStartsStorage, RegionComponentKind::{Exterior, Hole},
    region_boundary_walk_starts_capacity,
    select_region_boundary_walk_starts,
};

type Part<'a> = CanonicalRegionBoundary<'a, 'a, 'a, 'a, 'a, 'a, 'a, 'a, 'a, 'a, 'a>;

fn rotated_edges(part: &Part<'_>) -> Vec<Vec<usize>> {
    let plan = region_boundary_walk_starts_capacity(part, TOKEN).unwrap();
    let mut output = vec![u64::MAX; plan.output_layout().capacity()];
    let mut workspace = vec![u32::MAX; plan.workspace_layout().capacity()];
    let starts = select_region_boundary_walk_starts(
        part, RegionBoundaryWalkStartsStorage { output: &mut output, workspace: &mut workspace }, TOKEN,
    ).unwrap();
    assert!(core::ptr::eq(starts.source_partition(), part));
    assert_eq!(starts.edge_index(part.walk_count(), 0), None);
    (0..part.walk_count()).map(|w| {
        let source = part.walk(w).unwrap();
        let length = source.edges.len();
        let edges: Vec<_> = (0..length).map(|i| starts.edge_index(w, i).unwrap()).collect();
        assert_eq!(starts.edge_index(w, length), None);
        assert_eq!(starts.edge_index(w, usize::MAX), None);
        assert!(source.edges.contains(&edges[0]));
        let cycle: Vec<_> = source.edges.clone().cycle()
            .skip_while(|i| *i != edges[0]).take(length).collect();
        assert_eq!(edges, cycle);
        edges
    }).collect()
}

#[test]
fn rotates_from_nonminimal_source_start() {
    with_shapes([
        line([0, 1, -1], [1, 1], [2, 1]),
        line([1, 0, -2], [2, 1], [2, 2]),
        line([0, 1, -2], [2, 2], [1, 2]),
        line([1, 0, -1], [1, 2], [1, 1]),
    ], [0; 4], 0, |checked| extract(checked, |boundary| with_partition(boundary, |part| {
        let [edges]: [Vec<usize>; 1] = rotated_edges(part).try_into().unwrap();
        let points = |edge| part.edge(edge).unwrap().endpoints.map(|p| integral_point(part.point(p).unwrap()));
        // 上边的直线键 (0,1,-2) 最小，必须从该边开始沿逆时针方向走。
        assert_ne!(points(part.walk(0).unwrap().edges.start), [[2, 2], [1, 2]]);
        assert_eq!(edges.into_iter().map(points).collect::<Vec<_>>(), [
            [[2, 2], [1, 2]], [[1, 2], [1, 1]], [[1, 1], [2, 1]], [[2, 1], [2, 2]],
        ]);
    })));
}

#[test]
fn tangent_hole_preserves_complete_order_across_source_batches() {
    let [a, b] = circle(0, 2, CCW);
    let [c, d] = circle(-1, 1, CW);
    let check = |checked: &cosmos_support_checker::CheckedArrangementRegion<'_, '_, '_, '_, '_, '_, '_>,
                 pieces| {
        extract(checked, |boundary| with_partition(boundary, |part| {
            assert_eq!(part.piece_count(), pieces);
            let [edges]: [Vec<usize>; 1] = rotated_edges(part).try_into().unwrap();
            assert_eq!(edges.len(), 4);
            let left = part.walk(0).unwrap().left_component;
            // 最小首键是内圆从切点到原点的弧。两次经过切点的右侧分量不同。
            for (index, (points, carrier, direction, right)) in edges.into_iter().zip([
                ([[-2, 0], [0, 0]], [-1, 0, 1], CW, Hole),
                ([[0, 0], [-2, 0]], [-1, 0, 1], CW, Hole),
                ([[-2, 0], [2, 0]], [0, 0, 4], CCW, Exterior),
                ([[2, 0], [-2, 0]], [0, 0, 4], CCW, Exterior),
            ]) {
                let edge = part.edge(index).unwrap();
                assert_arc(&edge, carrier, direction);
                assert_eq!(edge.endpoints.map(|p| integral_point(part.point(p).unwrap())), points);
                assert_eq!(edge.left_component, left);
                assert_eq!(boundary.component_kind(edge.right_component), Some(right));
            }
        }));
    };
    with_shapes([a, b, c, d], [0; 4], 0, |checked| check(checked, 8));
    with_shapes(
        [d, a, line([1, -1, 0], [-3, -3], [3, 3]), c, b],
        [0, 0, 1, 0, 0],
        0,
        |checked| check(checked, 10),
    );
}

#[test]
fn empty_partition_has_zero_slots() {
    with_checked(&[], &[], 0, |checked| extract(checked, |boundary| with_partition(boundary, |part| {
        let plan = region_boundary_walk_starts_capacity(part, TOKEN).unwrap();
        assert_eq!(plan.output_layout().allocation_bytes(), 0);
        assert_eq!(plan.workspace_layout().allocation_bytes(), 0);
        assert!(rotated_edges(part).is_empty());
    })));
}

#[test]
fn separate_walks_keep_identity_with_reusable_storage() {
    with_shapes(annulus(), [0; 4], 0, |checked| extract(checked, |boundary| with_partition(boundary, |part| {
        let plan = region_boundary_walk_starts_capacity(part, TOKEN).unwrap();
        let slots = plan.output_layout().capacity();
        let words = plan.workspace_layout().capacity();
        assert_eq!(slots, 2);
        assert!(words > 0);
        let mut output = vec![u64::MAX; slots + 1];
        let mut workspace = vec![u32::MAX; words + 1];
        let state = CancellationState::new();
        state.request_cancel();
        assert_eq!(region_boundary_walk_starts_capacity(part, state.token()).err().unwrap().code, ErrorCode::Cancelled);
        for (end_output, end_workspace, cancel, expected) in [
            (slots - 1, words, TOKEN, ErrorCode::RepresentationCapacityExceeded),
            (slots, words - 1, TOKEN, ErrorCode::RepresentationCapacityExceeded),
            (0, 0, state.token(), ErrorCode::Cancelled),
        ] {
            let error = select_region_boundary_walk_starts(part, RegionBoundaryWalkStartsStorage {
                output: &mut output[..end_output], workspace: &mut workspace[..end_workspace],
            }, cancel).err().expect("失败不能封存起点");
            assert_eq!(error.code, expected);
            assert!(output.iter().all(|&slot| slot == u64::MAX));
            assert!(workspace.iter().all(|&word| word == u32::MAX));
        }
        for _ in 0..2 {
            let starts = select_region_boundary_walk_starts(part, RegionBoundaryWalkStartsStorage {
                output: &mut output, workspace: &mut workspace,
            }, TOKEN).unwrap();
            workspace[..words].fill(u32::MAX);
            for w in 0..slots {
                let source = part.walk(w).unwrap();
                assert_eq!(source.edges.len(), 2);
                for position in 0..2 {
                    let index = starts.edge_index(w, position).unwrap();
                    assert!(source.edges.contains(&index));
                    let edge = starts.source_partition().edge(index).unwrap();
                    assert_eq!(edge.left_component, source.left_component);
                    let kind = boundary.component_kind(edge.right_component).unwrap();
                    let (radius, direction) = match kind {
                        Exterior => (2, CCW),
                        Hole => (1, CW),
                        _ => panic!("规范边右侧须属于外部或孔"),
                    };
                    assert_arc(&edge, [0, 0, radius * radius], direction);
                    let points = edge.endpoints.map(|p| integral_point(part.point(p).unwrap()));
                    let [from, to] = if position == 0 { [-radius, radius] } else { [radius, -radius] };
                    assert_eq!(points, [[from, 0], [to, 0]]);
                }
            }
            assert_eq!(output[slots], u64::MAX);
            assert_eq!(workspace[words], u32::MAX);
        }
    })));
}
