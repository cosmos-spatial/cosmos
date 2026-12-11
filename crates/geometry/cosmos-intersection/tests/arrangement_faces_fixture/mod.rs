use crate::arrangement_components_fixture::TOKEN;
use cosmos_foundation::{CancellationToken, ErrorCode, Result};
use cosmos_intersection::{
    ArrangementComponents, ArrangementFaceStorage, ArrangementFaces, FaceProbeEvidence,
    ProbeEdgeSlot, ProbeHeightSlot,
};

pub fn with_faces(
    skeleton: &ArrangementComponents<'_, '_, '_, '_>,
    precision: u64,
    short: bool,
    cancel: CancellationToken<'_>,
    check: impl FnOnce(&ArrangementFaces<'_, '_, '_, '_, '_>),
) -> Result<()> {
    let cap = skeleton.arrangement_faces_capacity(precision, TOKEN)?;
    let mut probes = (0..cap.probe_slots())
        .map(|_| Default::default())
        .collect::<Vec<_>>();
    let mut amplitudes = vec![u32::MAX; cap.amplitudes_layout().capacity()];
    let mut cycle_faces = vec![usize::MAX; cap.cycle_slots()];
    let mut cycle_next = vec![usize::MAX; cap.cycle_slots()];
    let mut face_first = vec![usize::MAX; cap.group_slots()];
    let result = {
        let mut edges = vec![ProbeEdgeSlot::default(); cap.edge_slots()];
        let mut heights = vec![ProbeHeightSlot::default(); cap.height_slots()];
        let mut order = vec![usize::MAX; cap.projection_order_slots()];
        let mut tree = vec![usize::MAX; cap.projection_tree_slots()];
        let mut group_roots = vec![usize::MAX; cap.group_slots()];
        let mut workspace = vec![u32::MAX; cap.workspace_layout().capacity() - usize::from(short)];
        skeleton.arrangement_faces(
            precision,
            ArrangementFaceStorage {
                edges: &mut edges,
                heights: &mut heights,
                projection_order: &mut order,
                projection_tree: &mut tree,
                workspace: &mut workspace,
                group_roots: &mut group_roots,
                probes: &mut probes,
                amplitudes: &mut amplitudes,
                cycle_faces: &mut cycle_faces,
                cycle_next: &mut cycle_next,
                face_first: &mut face_first,
            },
            cancel,
        )?
    };
    // 暂存已经离开作用域，仍可读取同批见证与面索引。
    check(&result);
    Ok(())
}

/// 同一批缓冲经历部分写入后失败、成功以及成功借用到期后的再次成功。
pub fn retry_faces(
    skeleton: &ArrangementComponents<'_, '_, '_, '_>,
    check: impl Fn(&ArrangementFaces<'_, '_, '_, '_, '_>, &mut [u32]),
) {
    let cap = skeleton.arrangement_faces_capacity(16, TOKEN).unwrap();
    let mut probes = (0..cap.probe_slots())
        .map(|_| Default::default())
        .collect::<Vec<_>>();
    let mut amplitudes = vec![u32::MAX; cap.amplitudes_layout().capacity()];
    let mut cycle_faces = vec![usize::MAX; cap.cycle_slots()];
    let mut cycle_next = vec![usize::MAX; cap.cycle_slots()];
    let mut face_first = vec![usize::MAX; cap.group_slots()];
    let mut edges = vec![ProbeEdgeSlot::default(); cap.edge_slots()];
    let mut heights = vec![ProbeHeightSlot::default(); cap.height_slots()];
    let mut order = vec![usize::MAX; cap.projection_order_slots()];
    let mut tree = vec![usize::MAX; cap.projection_tree_slots()];
    let mut group_roots = vec![usize::MAX; cap.group_slots()];
    let mut workspace = vec![u32::MAX; cap.workspace_layout().capacity()];

    macro_rules! construct {
        ($method:ident, $precision:expr) => {
            skeleton.$method(
                $precision,
                ArrangementFaceStorage {
                    edges: &mut edges,
                    heights: &mut heights,
                    projection_order: &mut order,
                    projection_tree: &mut tree,
                    workspace: &mut workspace,
                    group_roots: &mut group_roots,
                    probes: &mut probes,
                    amplitudes: &mut amplitudes,
                    cycle_faces: &mut cycle_faces,
                    cycle_next: &mut cycle_next,
                    face_first: &mut face_first,
                },
                TOKEN,
            )
        };
    }
    assert_eq!(
        construct!(arrangement_faces, 8).err().expect("第二个分量不能隔离").code,
        ErrorCode::RepresentationCapacityExceeded
    );
    let written = skeleton
        .arrangement_faces_capacity(8, TOKEN)
        .unwrap()
        .amplitudes_layout()
        .capacity()
        / 2;
    assert!(amplitudes[..written].iter().any(|&word| word != u32::MAX));
    assert!(amplitudes[written..].iter().all(|&word| word == u32::MAX));
    assert!(construct!(try_arrangement_faces, 8).unwrap().is_none());
    for _ in 0..2 {
        let faces = construct!(arrangement_faces, 16).unwrap();
        check(&faces, &mut workspace);
    }
}

pub fn read_probe<'o>(
    faces: &ArrangementFaces<'o, '_, '_, '_, '_>,
    component: usize,
) -> FaceProbeEvidence<'o> {
    let mut workspace = vec![u32::MAX; faces.probe_workspace_layout().capacity()];
    faces
        .probe(component, &mut workspace, TOKEN)
        .unwrap()
        .unwrap()
}
