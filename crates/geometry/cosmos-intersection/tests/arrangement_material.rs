#[allow(dead_code)]
mod arrangement_components_fixture;
#[allow(dead_code)]
mod arrangement_faces_fixture;
mod arrangement_material_fixture;
#[allow(dead_code)]
mod canonical_support_fixture;
#[allow(dead_code)]
mod event_merge_support;
#[allow(dead_code)]
mod fragment_candidates_support;

use arrangement_components_fixture::TOKEN;
use arrangement_material_fixture::{
    all_faces, assert_diagonal, assert_oriented_source_sides, check_rejected, with_material,
};
use cosmos_foundation::{CancellationState, ErrorCode};
use cosmos_intersection::{
    ArcDirection::{Clockwise as CW, Counterclockwise as CCW},
    ArrangementMaterialStorage,
    MaterialMember::{Inside, Outside},
};
use event_merge_support::{Spec, arc, each_open, fragments, line};

#[test]
fn annular_pad_and_exact_line_intervals_agree() {
    fragments(
        [
            arc([0, 0, 4], [0, -2], [0, 2], CCW),
            arc([0, 0, 4], [0, 2], [0, -2], CCW),
            arc([0, 0, 1], [0, -1], [0, 1], CW),
            arc([0, 0, 1], [0, 1], [0, -1], CW),
            line([1, -1, 0], [-3, -3], [3, 3]),
        ],
        |input| {
            let contours = each_open(&input);
            all_faces(&contours[..4], |faces| {
                with_material(faces, &[0; 4], 1, 0, |material| {
                    assert_eq!(faces.face_count(), 3);
                    assert_eq!(material.member(faces.unbounded_face()), Some(Outside));
                    assert_eq!(
                        (0..3)
                            .filter(|&f| material.member(f) == Some(Inside))
                            .count(),
                        1
                    );
                    assert_oriented_source_sides(material, 4);
                });
            });
            all_faces(&contours, |faces| {
                let owners = [0, 0, 0, 0, 1];
                with_material(faces, &owners, 2, 0, |material| {
                    assert!(core::ptr::eq(material.faces(), faces));
                    assert!(core::ptr::eq(material.contour_owners(), &owners[..]));
                    assert_eq!((material.input_count(), material.input()), (2, Some(0)));
                    assert_oriented_source_sides(material, 4);
                    assert_diagonal(material);
                });
            });
        },
    );
}

#[test]
fn same_direction_nested_circles_require_two_and_reject() {
    let [out_a, out_b] = circle([0, 0, 4], 2);
    let [in_a, in_b] = circle([0, 0, 1], 1);
    fragments([out_a, out_b, in_a, in_b], |input| {
        all_faces(&each_open(&input), |faces| {
            check_rejected(faces, &[0; 4], 1, 0);
        });
    });
}

#[test]
fn shared_edges_use_actual_occurrences_and_never_cancel_same_input_repeats() {
    let [first, second] = circle([0, 0, 4], 2);
    let reverse_first = arc([0, 0, 4], [0, 2], [0, -2], CW);
    let reverse_second = arc([0, 0, 4], [0, -2], [0, 2], CW);
    fragments(
        [first, second, first, second, reverse_first, reverse_second],
        |input| {
            all_faces(&each_open(&input), |faces| {
                check_rejected(faces, &[0, 0, 0, 0, 2, 2], 3, 0);
                // 一顺一逆完整重走整圆，相消会错误交付空材料。
                check_rejected(faces, &[0, 0, 1, 1, 0, 0], 3, 0);
                let owners = [1, 1, 0, 0, 2, 2];
                // 整个圆边界朝外时，从无界 0 穿入需要 −1。
                check_rejected(faces, &owners, 3, 2);
                for input in [0, 1] {
                    with_material(faces, &owners, 3, input, |material| {
                        assert_eq!(material.member(faces.unbounded_face()), Some(Outside));
                        assert_eq!(faces.face_count(), 2);
                        for atom in 0..faces.components().rotation().events().edge_count() {
                            assert_eq!(material.atom_delta(atom), Some(1));
                        }
                    });
                }
            });
        },
    );
}

#[test]
fn every_parallel_dual_edge_is_checked_and_same_storage_can_retry() {
    fragments(circle([0, 0, 4], 2), |input| {
        all_faces(&each_open(&input), |faces| {
            let cap = faces.material_capacity().unwrap();
            let mut deltas = vec![i8::MAX; cap.atom_slots()];
            let mut members = vec![None; cap.face_slots()];
            let mut queue = vec![usize::MAX; cap.face_slots()];
            let cancellation = CancellationState::new();
            cancellation.request_cancel();
            macro_rules! classify {
                ($owners:expr, $token:expr, $short:expr) => {
                    faces.material_for_input(
                        $owners,
                        2,
                        0,
                        ArrangementMaterialStorage {
                            atom_deltas: &mut deltas,
                            members: &mut members,
                            queue: &mut queue[..cap.face_slots() - $short],
                        },
                        $token,
                    )
                };
            }
            assert_eq!(
                classify!(&[0, 0], cancellation.token(), 0)
                    .err()
                    .unwrap()
                    .code,
                ErrorCode::Cancelled
            );
            assert_eq!(
                classify!(&[0, 0], TOKEN, 1).err().unwrap().code,
                ErrorCode::InternalInvariantViolation
            );
            assert!(deltas.iter().all(|&x| x == i8::MAX));
            // 一条开半圆要求两侧的值不同，其补半圆要求相同。只检查生成树将遗漏冲突。
            assert_eq!(
                classify!(&[0, 1], TOKEN, 0).err().unwrap().code,
                ErrorCode::CandidateRejected
            );
            assert!(members.iter().all(Option::is_some));
            let full = classify!(&[0, 0], TOKEN, 0).unwrap();
            queue.fill(usize::MAX);
            assert_eq!(full.member(faces.unbounded_face()), Some(Outside));
            assert_oriented_source_sides(&full, 2);
            let empty = classify!(&[1, 1], TOKEN, 0).unwrap();
            assert!((0..faces.face_count()).all(|face| empty.member(face) == Some(Outside)));
        });
    });
}

#[test]
fn bridge_requires_zero_and_owner_table_covers_the_complete_batch() {
    fragments([line([0, 1, 0], [0, 0], [1, 0])], |input| {
        all_faces(&each_open(&input), |faces| {
            check_rejected(faces, &[0], 1, 0);
            for (owners, count, input) in
                [(&[][..], 1, 0), (&[0, 0], 1, 0), (&[2], 2, 0), (&[0], 1, 1)]
            {
                let cap = faces.material_capacity().unwrap();
                let error = faces
                    .material_for_input(
                        owners,
                        count,
                        input,
                        ArrangementMaterialStorage {
                            atom_deltas: &mut vec![0; cap.atom_slots()],
                            members: &mut vec![None; cap.face_slots()],
                            queue: &mut vec![0; cap.face_slots()],
                        },
                        TOKEN,
                    )
                    .err()
                    .unwrap();
                assert_eq!(error.code, ErrorCode::ContractMismatch);
            }
            with_material(faces, &[0], 2, 1, |material| {
                assert_eq!(material.half_edge_members(0), Some([Outside, Outside]));
                assert_eq!(material.half_edge_delta(0), Some(0));
            });
        });
    });
    all_faces(&[], |faces| {
        with_material(faces, &[], usize::MAX, usize::MAX - 1, |material| {
            assert_eq!(faces.face_count(), 1);
            assert_eq!(material.member(faces.unbounded_face()), Some(Outside));
            assert_eq!(material.member(1), None);
            assert_eq!(material.atom_delta(0), None);
            assert_eq!(material.half_edge_delta(0), None);
            assert_eq!(material.half_edge_members(0), None);
        });
    });
}

fn circle(carrier: [i32; 3], radius: i32) -> [Spec; 2] {
    [
        arc(carrier, [0, -radius], [0, radius], CCW),
        arc(carrier, [0, radius], [0, -radius], CCW),
    ]
}
