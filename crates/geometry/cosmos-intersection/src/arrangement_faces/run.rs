use super::{
    bounds,
    capacity::{EVIDENCE_RATIONALS, overflow},
    geometry::Geometry,
    group, height, isolation,
    probe_record::FaceProbeSlot,
    projection::Projection,
    rational_work::Scratch,
    ray,
    result::{ArrangementFaces, FaceProbeEvidence},
    storage::{ArrangementFaceStorage, prefix},
    window,
};
use crate::{ArrangementComponents, overlap_preflight::observe, storage::slots};
use cosmos_foundation::{CancellationToken, Result};

impl<'s, 'a, 'n, 'd> ArrangementComponents<'s, 'a, 'n, 'd> {
    /// @brief 由同批线弧骨架生成有理探测见证及平面补集面。
    /// @pre 槽完全初始化且彼此独占，按同批和同精化许可的容量规划预备。
    /// @post 每分量都有隔离的有理起点及实际首次命中或完整排除。每条半边两侧均可读，
    /// 面 0 为唯一无界面。空骨架仅有面 0；辅助坐标不参与骨架身份。
    /// @complexity 以 V/A/E 表示细分顶点、原子边、细分子边数，B=V+2A 为坏高度
    /// 槽上界。预处理 O((E+B)log(E+B+1)) 次精确比较；每次窗口或射线只枚举
    /// Y 投影相交的 J 条子边，树步骤 O((J+1)log(E+1))，精确算术 O(J+log(E+1)) 次。
    /// 每分量另需 O(log²(B+2)) 次高度比较，重复窗口数受精化位数的对数约束。
    /// 每次算术依实际位长收费；重合投影会增大 J。没有隐式分配或并行。
    /// @warning 未隔离、短槽、算术失败或取消均不交付面，槽可复用。
    /// @thread_safety 成功视图只借同批骨架和结果列，查询暂存可立即复用。
    /// 失败后或成功视图结束后，整组槽可再次独占借用。
    pub fn arrangement_faces<'o>(
        &'o self,
        max_refinement_bits: u64,
        storage: ArrangementFaceStorage<'o, '_>,
        cancel: CancellationToken<'_>,
    ) -> Result<ArrangementFaces<'o, 's, 'a, 'n, 'd>> {
        self.try_arrangement_faces(max_refinement_bits, storage, cancel)?
            .ok_or_else(overflow)
    }

    /// @brief 使用给定精化许可尝试构造完整面，成功及存储合同同 [Self::arrangement_faces]。
    /// @return 仅当有效隔离窗在给定许可内未能排除其他分量时返回 None。
    /// 容量不足、算术和取消仍为原始错误。None 后整组独占槽可释放或重用。
    pub fn try_arrangement_faces<'o>(
        &'o self,
        max_refinement_bits: u64,
        storage: ArrangementFaceStorage<'o, '_>,
        cancel: CancellationToken<'_>,
    ) -> Result<Option<ArrangementFaces<'o, 's, 'a, 'n, 'd>>> {
        let capacity = self.arrangement_faces_capacity(max_refinement_bits, cancel)?;
        let probes = prefix(storage.probes, capacity.probe_slots())?;
        let amplitudes = prefix(storage.amplitudes, capacity.amplitudes_layout().capacity())?;
        let cycle_faces = prefix(storage.cycle_faces, capacity.cycle_slots())?;
        let cycle_next = prefix(storage.cycle_next, capacity.cycle_slots())?;
        let face_first = prefix(storage.face_first, capacity.group_slots())?;
        let group_roots = prefix(storage.group_roots, capacity.group_slots())?;
        let edges = prefix(storage.edges, capacity.edge_slots())?;
        let heights = prefix(storage.heights, capacity.height_slots())?;
        let order = prefix(storage.projection_order, capacity.projection_order_slots())?;
        let tree = prefix(storage.projection_tree, capacity.projection_tree_slots())?;
        let workspace = prefix(storage.workspace, capacity.workspace_layout().capacity())?;
        if !probes.is_empty() {
            let (comparison, working) =
                workspace.split_at_mut(capacity.comparison.amplitude_layout().capacity());
            let mut geom = Geometry {
                skeleton: self,
                workspace: comparison,
                capacity: &capacity.comparison,
                cancel,
            };
            let mut math = Scratch::new(working, capacity.work_words, cancel);
            bounds::build(edges, &mut geom)?;
            let projection = Projection::build(edges, order, tree, &mut geom)?;
            let bad = height::arrange(heights, &mut geom)?;
            let words = capacity.read.value_words();
            let rows = amplitudes.chunks_exact_mut(2 * EVIDENCE_RATIONALS * words);
            for (component, (slot, evidence)) in probes.iter_mut().zip(rows).enumerate() {
                observe(cancel)?;
                let [x0, x1, y0, y1, west, height, center, root] =
                    slots::<EVIDENCE_RATIONALS>(evidence, words);
                let vertex = self.components()[component].leftmost_vertex;
                let Some(refinement_bits) = isolation::choose(
                    component,
                    vertex,
                    max_refinement_bits,
                    &projection,
                    &mut geom,
                    &mut math,
                )? else {
                    observe(cancel)?;
                    return Ok(None);
                };
                let envelope = window::rectangle(
                    self,
                    vertex,
                    refinement_bits,
                    [x0, x1, y0, y1, west],
                    &mut math,
                )?;
                let y = height::choose(&envelope.y, bad, height, &mut geom, &mut math)?;
                let start = [envelope.west, y];
                let hit = ray::first(
                    component,
                    &start,
                    &projection,
                    [center, root],
                    &mut geom,
                    &mut math,
                )?;
                *slot = FaceProbeSlot::capture(&FaceProbeEvidence {
                    x_bounds: envelope.x,
                    y_bounds: envelope.y,
                    start,
                    hit,
                    refinement_bits,
                });
            }
        }
        let count = group::assign(
            self,
            probes,
            cycle_faces,
            cycle_next,
            face_first,
            group_roots,
            cancel,
        )?;
        observe(cancel)?;
        Ok(Some(ArrangementFaces {
            components: self,
            probes,
            amplitudes,
            read: capacity.read,
            cycle_faces,
            cycle_next,
            face_first: &face_first[..count],
        }))
    }
}
