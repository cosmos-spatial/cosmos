mod support;
use support::*;

use arrangement_components_fixture::TOKEN;
use cosmos_foundation::{CancellationState, ErrorCode};
use cosmos_intersection::ArcDirection::{Clockwise as CW, Counterclockwise as CCW};
use cosmos_region_boundary::RegionComponentKind::{Exterior, Hole, Interior};
use cosmos_region_boundary_checker::{RegionBoundaryCheckStorage, region_boundary_check_capacity, verify_region_boundary_numbering};
use event_merge_support::{arc, line};
use fixture::{certify, circle, with_material_certificates, with_numbering};
use region_boundary_fixture::{with_checked, with_shapes};

#[test]
fn checks_tangent_hole_across_auxiliary_cuts() {
    let [a, b] = circle(0, 2, CCW);
    let [c, d] = circle(-1, 1, CW);
    let diagonal = line([1, -1, 0], [-3, -3], [3, 3]);
    with_shapes([d, a, diagonal, c, b], [0, 0, 1, 0, 0], 0, |checked| {
        with_numbering(checked, |candidate| {
            let view = certify(checked, candidate);
            assert_eq!(view.source_component_keys().source_walk_starts().source_partition().piece_count(), 10);
            assert_eq!((view.point_count(), view.edge_count(), view.walk_count(), view.component_count()), (3, 4, 1, 3));
            assert_eq!(view.component(2).unwrap().kind, Hole);
            let right: Vec<_> = (0..4).map(|edge| view.edge(edge).unwrap().right_component).collect();
            assert_eq!(right, [2, 2, 0, 0]);
        });
    });
}

#[test]
fn checks_whole_circles_spanning_walks_and_partial_long_arc() {
    let top = [0, 4];
    let bottom = [0, -4];
    with_shapes([
        arc([-3, 0, 25], top, bottom, CCW), arc([3, 0, 25], bottom, top, CW),
        arc([3, 0, 25], bottom, top, CCW), arc([-3, 0, 25], top, bottom, CW),
    ], [0; 4], 0, |checked| with_numbering(checked, |candidate| {
        let view = certify(checked, candidate);
        assert_eq!((view.point_count(), view.edge_count(), view.walk_count()), (6, 8, 2));
    }));
    with_shapes([
        arc([0, 0, 25], [3, 4], [3, -4], CCW),
        line([2, 0, -6], [3, -4], [3, 0]), line([-1, 0, 3], [3, 0], [3, 4]),
    ], [0; 3], 0, |checked| with_numbering(checked, |candidate| {
        let view = certify(checked, candidate);
        assert_eq!((view.point_count(), view.edge_count(), view.walk_count()), (2, 2, 1));
    }));
    with_shapes([
        arc([2, -3, 2], [3, -2], [1, -2], CCW),
        arc([2, -3, 2], [1, -2], [3, -2], CCW),
    ], [0; 2], 0, |checked| with_numbering(checked, |candidate| {
        let view = certify(checked, candidate);
        assert_eq!((view.point_count(), view.edge_count(), view.walk_count()), (2, 2, 1));
        for point in 0..2 {
            assert!(matches!(view.point(point), Some(cosmos_intersection::FragmentIntersectionPoint::Constructed(_))));
        }
    }));
}

#[test]
fn numbering_workspace_includes_wider_unselected_circle_extreme() {
    let [a, b] = circle(1023, 1, CCW);
    with_shapes([
        line([0, 1, 0], [0, 0], [1, 0]),
        line([1, 1, -1], [1, 0], [0, 1]),
        line([1, 0, 0], [0, 1], [0, 0]),
        a, b,
    ], [0, 0, 0, 1, 1], 0, |checked| with_numbering(checked, |candidate| {
        let skeleton = checked.material().faces().components();
        assert_eq!(skeleton.vertex_count() - skeleton.rotation().events().point_count(), 2);
        assert_eq!(candidate.edge_count(), 3);
        // 未选中的圆保留在已检骨架。右极值 1024 首次用到 11 位，选中三角形的边键更窄。
        let expected = cosmos_numeric::quadratic_comparison_capacity(11).unwrap().amplitude_layout().capacity();
        let actual = region_boundary_check_capacity(checked, candidate, TOKEN).unwrap();
        assert_eq!(actual.workspace_layout().capacity(), expected);
        for edge in 0..candidate.edge_count() {
            let key = candidate.edge_key(edge).unwrap();
            assert!(key.comparison_workspace_layout(&key, TOKEN).unwrap().capacity() < expected);
        }
        certify(checked, candidate);
    }));
}

#[test]
fn checks_touching_but_separate_copper_islands() {
    let [a, b] = circle(-1, 1, CCW);
    let [c, d] = circle(1, 1, CCW);
    with_shapes([a, b, c, d], [0; 4], 0, |checked| with_numbering(checked, |candidate| {
        let view = certify(checked, candidate);
        assert_eq!(view.walk_count(), 2);
        assert_eq!(view.component_count(), 3);
        for component in 1..3 {
            let entry = view.component(component).unwrap();
            assert_eq!(entry.kind, Interior);
            assert_eq!(entry.member_count, 1);
        }
    }));
}

#[test]
fn checks_empty_selection_over_all_faces_and_empty_arrangement() {
    let [a, b] = circle(0, 2, CCW);
    with_shapes([a, b], [0; 2], 1, |checked| with_numbering(checked, |candidate| {
        assert!(checked.material().faces().face_count() > 1);
        let plan = region_boundary_check_capacity(checked, candidate, TOKEN).unwrap();
        assert_eq!(plan.workspace_layout().capacity(), 0);
        assert_empty(certify(checked, candidate));
    }));
    with_checked(&[], &[], 0, |checked| with_numbering(checked, |candidate| {
        assert_empty(certify(checked, candidate));
    }));
}

fn assert_empty(view: &cosmos_region_boundary::RegionBoundaryNumbering<'_, '_>) {
    assert_eq!((view.point_count(), view.edge_count(), view.walk_count(), view.component_count()), (0, 0, 0, 1));
    let exterior = view.component(0).unwrap();
    assert_eq!(exterior.kind, Exterior);
    assert_eq!(exterior.member_count, 0);
}

#[test]
fn binds_exact_material_and_actual_numbering() {
    with_material_certificates(|producer, checked, other_input| with_numbering(producer, |candidate| {
        assert!(!core::ptr::eq(producer, checked));
        assert!(core::ptr::eq(producer.material(), checked.material()));
        assert!(core::ptr::eq(candidate, certify(checked, candidate)));
        assert!(core::ptr::eq(producer.material().faces(), other_input.material().faces()));
        assert_eq!(region_boundary_check_capacity(other_input, candidate, TOKEN).err().unwrap().code, ErrorCode::CandidateRejected);
        let shapes = circle(0, 2, CCW);
        with_shapes(shapes, [0; 2], 0, |foreign| {
            assert_eq!(region_boundary_check_capacity(foreign, candidate, TOKEN).err().unwrap().code, ErrorCode::CandidateRejected);
            let mut indices = [u64::MAX; 1];
            let mut workspace = [u32::MAX; 1];
            let error = verify_region_boundary_numbering(foreign, candidate, RegionBoundaryCheckStorage {
                indices: &mut indices, workspace: &mut workspace,
            }, TOKEN).err().unwrap();
            assert_eq!(error.code, ErrorCode::CandidateRejected);
            assert_eq!((indices, workspace), ([u64::MAX], [u32::MAX]));
        });
    }));
}

#[test]
fn short_regions_and_cancellation_do_not_sign_or_modify_work() {
    with_shapes(circle(0, 2, CCW), [0; 2], 0, |checked| with_numbering(checked, |candidate| {
        let plan = region_boundary_check_capacity(checked, candidate, TOKEN).unwrap();
        let n = plan.indices_layout().capacity();
        let w = plan.workspace_layout().capacity();
        let mut indices = vec![u64::MAX; n + 1];
        let mut workspace = vec![u32::MAX; w + 1];
        let state = CancellationState::new();
        state.request_cancel();
        for (ni, nw, cancel, expected) in [
            (n - 1, w, TOKEN, ErrorCode::RepresentationCapacityExceeded),
            (n, w - 1, TOKEN, ErrorCode::RepresentationCapacityExceeded),
            (n - 1, w - 1, state.token(), ErrorCode::Cancelled),
        ] {
            let result = verify_region_boundary_numbering(checked, candidate, RegionBoundaryCheckStorage {
                indices: &mut indices[..ni], workspace: &mut workspace[..nw],
            }, cancel);
            assert_eq!(result.err().unwrap().code, expected);
            assert!(indices.iter().all(|&x| x == u64::MAX));
            assert!(workspace.iter().all(|&x| x == u32::MAX));
        }
        let result = verify_region_boundary_numbering(checked, candidate, RegionBoundaryCheckStorage {
            indices: &mut indices, workspace: &mut workspace,
        }, TOKEN).unwrap();
        assert_eq!((indices[n], workspace[w]), (u64::MAX, u32::MAX));
        indices.fill(0);
        workspace.fill(0);
        assert!(core::ptr::eq(result.candidate(), candidate));
        assert_eq!(result.candidate().edge_count(), 2);
    }));
}
