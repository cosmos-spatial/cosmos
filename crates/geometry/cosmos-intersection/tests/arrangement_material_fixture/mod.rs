use crate::arrangement_components_fixture::{TOKEN, complete};
use crate::arrangement_faces_fixture::with_faces;
use crate::event_merge_support::{assert_vertex, overlap::segment::q, r};
use cosmos_foundation::ErrorCode;
use cosmos_intersection::{
    ArrangementFaces, ArrangementMaterial, ArrangementMaterialStorage, ContourInput,
    MaterialMember::{Inside, Outside},
};

pub(super) fn all_faces(
    contours: &[ContourInput<'_, '_, '_>],
    check: impl FnOnce(&ArrangementFaces<'_, '_, '_, '_, '_>),
) {
    complete(contours, |skeleton| {
        with_faces(skeleton, 16, false, TOKEN, check).unwrap()
    });
}

pub(super) fn with_material(
    faces: &ArrangementFaces<'_, '_, '_, '_, '_>,
    owners: &[usize],
    count: usize,
    input: usize,
    check: impl FnOnce(&ArrangementMaterial<'_, '_, '_, '_, '_, '_>),
) {
    let cap = faces.material_capacity().unwrap();
    let mut deltas = vec![i8::MAX; cap.atom_slots()];
    let mut members = vec![Some(Inside); cap.face_slots()];
    let result = {
        let mut queue = vec![usize::MAX; cap.face_slots()];
        faces
            .material_for_input(
                owners,
                count,
                input,
                ArrangementMaterialStorage {
                    atom_deltas: &mut deltas,
                    members: &mut members,
                    queue: &mut queue,
                },
                TOKEN,
            )
            .unwrap()
    };
    check(&result);
}

pub(super) fn check_rejected(
    faces: &ArrangementFaces<'_, '_, '_, '_, '_>,
    owners: &[usize],
    count: usize,
    input: usize,
) {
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
        .expect("非法材料边界不得交付结果");
    assert_eq!(error.code, ErrorCode::CandidateRejected);
}

pub(super) fn assert_oriented_source_sides(
    material: &ArrangementMaterial<'_, '_, '_, '_, '_, '_>,
    count: usize,
) {
    use cosmos_intersection::SourceDirection::Forward;

    let skeleton = material.faces().components();
    let events = skeleton.rotation().events();
    let mut refined = false;
    for atom in 0..events.edge_count() {
        let (source, direction) = events.edge_sources(atom).unwrap().next().unwrap();
        if events.source(source).unwrap().contour() >= count {
            continue;
        }
        let children = skeleton.subedges(atom).unwrap();
        refined |= children.len() > 1;
        let forward = direction == Forward;
        assert_eq!(
            material.atom_delta(atom),
            Some(if forward { 1 } else { -1 })
        );
        for child in children {
            let half = 2 * child + usize::from(!forward);
            assert_eq!(material.half_edge_delta(half), Some(1));
            assert_eq!(material.half_edge_delta(half ^ 1), Some(-1));
            assert_eq!(material.half_edge_members(half), Some([Inside, Outside]));
            assert_eq!(
                material.half_edge_members(half ^ 1),
                Some([Outside, Inside])
            );
        }
    }
    assert!(refined, "该用例应覆盖原子弧的二价极值细分");
}

pub(super) fn assert_diagonal(material: &ArrangementMaterial<'_, '_, '_, '_, '_, '_>) {
    let skeleton = material.faces().components();
    let events = skeleton.rotation().events();
    let mut diagonal = Vec::new();
    for atom in 0..events.edge_count() {
        if events
            .edge_sources(atom)
            .unwrap()
            .any(|(source, _)| events.source(source).unwrap().contour() == 4)
        {
            let edge = events.edge(atom).unwrap();
            diagonal.push((edge.endpoints(), atom));
        }
    }
    diagonal.sort_unstable();
    assert_eq!(diagonal.len(), 5);
    let cuts = [
        r(-3, 1),
        q((0, 1), false, (2, 1)),
        q((0, 1), false, (1, 2)),
        q((0, 1), true, (1, 2)),
        q((0, 1), true, (2, 1)),
        r(3, 1),
    ];
    for (i, (([start, end], atom), member)) in diagonal
        .into_iter()
        .zip([Outside, Inside, Outside, Inside, Outside])
        .enumerate()
    {
        assert_vertex(events, start, [cuts[i]; 2]);
        assert_vertex(events, end, [cuts[i + 1]; 2]);
        assert_eq!(material.atom_delta(atom), Some(0));
        for child in skeleton.subedges(atom).unwrap() {
            let half = 2 * child;
            assert_eq!(material.half_edge_delta(half), Some(0));
            assert_eq!(material.half_edge_members(half), Some([member; 2]));
            if member == Inside {
                let [left, right] = material.faces().half_edge_faces(half).unwrap();
                assert_ne!(left, right, "查询线分开真实面，但不改变两侧材料值");
            }
        }
    }
}
