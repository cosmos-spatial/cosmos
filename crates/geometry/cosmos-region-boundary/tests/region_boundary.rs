#[path = "../../cosmos-intersection/tests/arrangement_components_fixture/mod.rs"]
mod arrangement_components_fixture;
#[path = "../../cosmos-intersection/tests/arrangement_faces_fixture/mod.rs"]
#[allow(dead_code)]
mod arrangement_faces_fixture;
#[path = "../../cosmos-intersection/tests/arrangement_material_fixture/mod.rs"]
#[allow(dead_code)]
mod arrangement_material_fixture;
#[path = "../../cosmos-intersection/tests/canonical_support_fixture/mod.rs"]
#[allow(dead_code)]
mod canonical_support_fixture;
mod canonical_partition;
#[path = "../../cosmos-intersection/tests/event_merge_support/mod.rs"]
#[allow(dead_code)]
mod event_merge_support;
#[path = "../../cosmos-intersection/tests/fragment_candidates_support/mod.rs"]
#[allow(dead_code)]
mod fragment_candidates_support;
mod region_boundary_fixture;
mod region_pair;

use arrangement_components_fixture::TOKEN;
use cosmos_intersection::ArcDirection::{self, Clockwise as CW, Counterclockwise as CCW};
use cosmos_region_boundary::RegionComponentKind::{Exterior, Hole};
use event_merge_support::{Spec, arc, line, p};
use region_boundary_fixture::{extract, with_checked, with_shapes};

fn circle(x: i32, radius: i32, dir: ArcDirection) -> [Spec; 2] {
    let carrier = [x, 0, radius * radius];
    let a = [x, -radius];
    let b = [x, radius];
    [arc(carrier, a, b, dir), arc(carrier, b, a, dir)]
}

fn annulus() -> [Spec; 4] {
    let [a, b] = circle(0, 2, CCW);
    let [c, d] = circle(0, 1, CW);
    [a, b, c, d]
}

#[test]
fn tangent_disks_share_exact_point_without_joining_interiors() {
    let [a, b] = circle(-1, 1, CCW);
    let [c, d] = circle(1, 1, CCW);
    with_shapes([a, b, c, d], [0; 4], 0, |checked| {
        extract(checked, |result| {
            let skeleton = checked.material().faces().components();
            assert_eq!(result.interior_components().len(), 2);
            assert_eq!(result.holes().len(), 0);
            assert_eq!(result.walk_count(), 2);
            assert_eq!(result.boundary_edge_count(), 8);
            let mut touches = Vec::new();
            let mut interiors = Vec::new();
            for i in 0..2 {
                let walk = result.walk(i).unwrap();
                assert_eq!(walk.edges.len(), 4);
                interiors.push(walk.left_component);
                let mut vertices: Vec<_> = walk.edges.map(|i| {
                    let edge = result.boundary_edge(i).unwrap();
                    assert_eq!(edge.right_component, result.exterior_component());
                    edge.endpoints[0]
                }).collect();
                vertices.sort_unstable();
                touches.push(vertices);
            }
            assert_ne!(interiors[0], interiors[1]);
            let shared: Vec<_> = touches[0].iter().copied().filter(|v| touches[1].contains(v)).collect();
            assert_eq!(shared.len(), 1);
            canonical_support_fixture::assert_exact(skeleton.point(shared[0]).unwrap(), p([0, 0]));
        });
    });
}

#[test]
fn tangent_hole_switches_right_component_in_one_walk() {
    let [a, b] = circle(0, 2, CCW);
    let [c, d] = circle(-1, 1, CW);
    with_shapes([a, b, c, d], [0; 4], 0, |checked| {
        extract(checked, |result| {
            let skeleton = checked.material().faces().components();
            let events = skeleton.rotation().events();
            assert_eq!(result.interior_components().len(), 1);
            assert_eq!(result.holes().len(), 1);
            assert_eq!(result.walk_count(), 1);
            let walk = result.walk(0).unwrap();
            let mut from = Vec::new();
            let mut kinds = Vec::new();
            for i in walk.edges {
                let edge = result.boundary_edge(i).unwrap();
                from.push(edge.endpoints[0]);
                let kind = result.component_kind(edge.right_component).unwrap();
                let (source, _) = skeleton.sources(edge.half_edge).unwrap().next().unwrap();
                assert_eq!(kind, if events.source(source).unwrap().contour() < 2 { Exterior } else { Hole });
                kinds.push(kind);
            }
            assert_eq!(from.len(), 8);
            assert_eq!(kinds.iter().filter(|&&kind| kind == Hole).count(), 4);
            assert_eq!((0..kinds.len()).filter(|&i| kinds[i] != kinds[(i + 1) % kinds.len()]).count(), 2);
            from.sort_unstable();
            let repeated: Vec<_> = from.windows(2).filter(|pair| pair[0] == pair[1]).collect();
            assert_eq!(repeated.len(), 1);
            canonical_support_fixture::assert_exact(skeleton.point(repeated[0][0]).unwrap(), p([-2, 0]));
        });
    });
}

#[test]
fn auxiliary_diagonal_merges_equal_member_faces_on_both_sides() {
    use cosmos_intersection::MaterialMember::{Inside, Outside};

    let check = |checked: &cosmos_support_checker::CheckedArrangementRegion<'_, '_, '_, '_, '_, '_, '_>,
                 face_count: usize, edge_count: usize| {
        let material = checked.material();
        let faces = material.faces();
        extract(checked, |result| {
            assert_eq!(faces.face_count(), face_count);
            assert_eq!(result.interior_components().len(), 1, "辅助开边不切断环带");
            assert_eq!(result.holes().len(), 1, "辅助开边不切断孔");
            assert_eq!(result.walk_count(), 2);
            assert_eq!(result.boundary_edge_count(), edge_count);
            let hole = result.holes().next().unwrap();
            let mut exterior_edges = 0;
            let mut hole_edges = 0;
            for walk in 0..result.walk_count() {
                let walk = result.walk(walk).unwrap();
                let mut sides = walk.edges.map(|i| result.boundary_edge(i).unwrap().right_component);
                let first = sides.next().unwrap();
                let count = 1 + sides.map(|side| { assert_eq!(side, first); 1 }).sum::<usize>();
                if first == result.exterior_component() {
                    exterior_edges += count;
                } else {
                    assert_eq!(first, hole);
                    hole_edges += count;
                }
            }
            assert_eq!([exterior_edges, hole_edges], [edge_count / 2; 2]);
            let mut actual_members = [0, 0, 0];
            for face in 0..face_count {
                let label = result.face_component(face).unwrap();
                match material.member(face).unwrap() {
                    Inside => {
                        assert_eq!(Some(label), result.interior_components().next());
                        actual_members[1] += 1;
                    }
                    Outside if label == hole => actual_members[2] += 1,
                    Outside => {
                        assert_eq!(label, result.exterior_component());
                        actual_members[0] += 1;
                    }
                }
            }
            assert_eq!(actual_members, [1, (face_count - 1) / 2, (face_count - 1) / 2]);
        });
    };
    with_shapes(annulus(), [0; 4], 0, |checked| check(checked, 3, 8));
    let [a, b, c, d] = annulus();
    with_shapes(
        [a, b, c, d, line([1, -1, 0], [-3, -3], [3, 3])],
        [0, 0, 0, 0, 1],
        0,
        |checked| check(checked, 5, 12),
    );
}

#[test]
fn empty_selection_and_empty_arrangement_have_only_exterior() {
    let check = |checked: &cosmos_support_checker::CheckedArrangementRegion<'_, '_, '_, '_, '_, '_, '_>| {
        extract(checked, |result| {
            assert_eq!(result.boundary_edge_count(), 0);
            assert_eq!(result.walk_count(), 0);
            assert_eq!(result.interior_components().len(), 0);
            assert_eq!(result.holes().len(), 0);
            assert_eq!(result.component_kind(result.exterior_component()), Some(Exterior));
            let faces = checked.material().faces();
            for face in 0..faces.face_count() {
                assert_eq!(result.face_component(face), Some(result.exterior_component()));
            }
            assert!(result.boundary_edge(0).is_none());
            assert!(result.walk(0).is_none());
            assert!(result.face_component(faces.face_count()).is_none());
            assert!(result.component_kind(result.exterior_component() + 1).is_none());
        });
    };
    with_shapes(annulus(), [0; 4], 1, check);
    with_checked(&[], &[], 0, check);
}

#[test]
fn short_and_cancelled_calls_leave_storage_reusable() {
    use cosmos_foundation::{CancellationState, ErrorCode};
    use cosmos_region_boundary::{RegionBoundaryStorage, extract_region_boundary, region_boundary_capacity};

    with_shapes(annulus(), [0; 4], 0, |checked| {
        let cap = region_boundary_capacity(checked, TOKEN).unwrap();
        let o = cap.output_layout().capacity();
        let w = cap.workspace_layout().capacity();
        let mut output = vec![u64::MAX; o + 1];
        let mut workspace = vec![u64::MAX; w + 1];
        let state = CancellationState::new();
        state.request_cancel();
        for (end_o, end_w, cancel, expected) in [
            (o - 1, w, TOKEN, ErrorCode::RepresentationCapacityExceeded),
            (o, w - 1, TOKEN, ErrorCode::RepresentationCapacityExceeded),
            (o, w, state.token(), ErrorCode::Cancelled),
        ] {
            let error = extract_region_boundary(
                checked,
                RegionBoundaryStorage { output: &mut output[..end_o], workspace: &mut workspace[..end_w] },
                cancel,
            )
            .err()
            .expect("失败时不得封存结果");
            assert_eq!(error.code, expected);
            assert!(output.iter().chain(&workspace).all(|&value| value == u64::MAX));
        }
        for _ in 0..2 {
            let result = extract_region_boundary(
                checked,
                RegionBoundaryStorage { output: &mut output, workspace: &mut workspace },
                TOKEN,
            )
            .unwrap();
            assert_eq!(workspace[w], u64::MAX);
            workspace[..w].fill(0);
            assert_eq!(result.walk_count(), 2);
            assert_eq!(result.holes().len(), 1);
            assert_eq!(output[o], u64::MAX);
        }
    });
}
