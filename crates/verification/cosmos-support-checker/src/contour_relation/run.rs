use super::{
    capacity::contour_relation_capacity,
    classify::{PointClassifier, overlap},
    incidence::Incidences,
    kind::RelationScope,
    result::ContourRelationConclusion,
    visits::two_at,
};
use crate::{
    CheckedEventEmbedding,
    error::{observe, overflow, rejected},
};
use cosmos_foundation::{CancellationToken, Result};

/// 调用方按 `contour_relation_capacity` 预留并计量的两组已初始化独占槽。
pub struct ContourRelationStorage<'w> {
    pub indices: &'w mut [u64],
    pub workspace: &'w mut [u32],
}

/// @brief 从已独立核过的实际原轮廓和事件识别整批的一处关系，或确证全批无关系。
/// @pre 核验凭据必须来自本次权威轮廓；它绑定实际开边、边端和有向原始来源。
/// 暂存独占已初始化，调用方计量暂存与已有输入、候选和调用控制。
/// @post 成功返回自持结论。正例可选任一处，来源按原输入次序。负例覆盖同轮廓与跨轮廓。
/// @complexity V 顶点、E 原子边、J 开边来源、L 精确分量位长。时间 O(V+E+J+L³)，索引 O(V+E)，
/// 精确工作区 O(L) 位。以上为已检嵌入之后的成本。
/// @note 先找非零开边的不同原始来源。若均单重，枚举全部边端并按原邻接配对；
/// 一点有不同真实经过即可给出点关系。只有该检查整批无见证才可返回无关系。
/// @thread_safety 已检输入只读，无共享可写状态和动态分配，所有暂存可在返回后复用。
pub fn recognize_contour_relation(
    embedding: &CheckedEventEmbedding<'_, '_, '_, '_, '_, '_>,
    storage: ContourRelationStorage<'_>,
    cancel: CancellationToken<'_>,
) -> Result<ContourRelationConclusion> {
    recognize_in_scope(embedding, storage, RelationScope::EntireBatch, cancel)
}

/// 在已检嵌入的实际开边来源和完整经过中寻找满足作用域的两个不同出现。
pub(super) fn recognize_in_scope(
    embedding: &CheckedEventEmbedding<'_, '_, '_, '_, '_, '_>,
    storage: ContourRelationStorage<'_>,
    scope: RelationScope,
    cancel: CancellationToken<'_>,
) -> Result<ContourRelationConclusion> {
    let capacity = contour_relation_capacity(embedding, cancel)?;
    let events = embedding.events();
    let indices = storage.indices.get_mut(..capacity.indices_layout().capacity())
        .ok_or_else(overflow)?;
    let mut classifier = PointClassifier::new(&capacity, storage.workspace, cancel)?;
    for edge in 0..events.edge_count() {
        observe(cancel)?;
        let mut covers = events.edge_sources(edge).ok_or_else(rejected)?;
        let (first, _) = covers.next().ok_or_else(rejected)?;
        let contour = events.source(first).ok_or_else(rejected)?.contour();
        for (second, _) in covers {
            observe(cancel)?;
            if scope == RelationScope::AcrossContours && events.source(second).ok_or_else(rejected)?.contour() == contour {
                continue;
            }
            let report = overlap(events, first, second)?;
            observe(cancel)?;
            return Ok(ContourRelationConclusion(Some(report)));
        }
    }
    let incidence = Incidences::new(events, indices, cancel)?;
    for vertex in 0..events.point_count() {
        observe(cancel)?;
        if let Some(pair) = two_at(events, &incidence, vertex, scope, |_| true, cancel)? {
            let report = classifier.at(events, vertex, pair)?;
            observe(cancel)?;
            return Ok(ContourRelationConclusion(Some(report)));
        }
    }
    observe(cancel)?;
    Ok(ContourRelationConclusion(None))
}
