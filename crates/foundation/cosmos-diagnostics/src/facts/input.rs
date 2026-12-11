use super::{NumberFact, PropertyDomain, PropertyCoverage, GraphOriginCarrier, GraphReferenceKind};

/// 已取得的输入标量投影；不扫描或保留输入，不认证各长度之间的业务关系。
/// 数值均为精确 u64 分类；NaturalPair 的槽为 u32 limb 槽。
#[derive(Debug, Eq, PartialEq)]
pub enum Input {
    Unavailable,
    NotApplicable,
    PointSet {
        points: NumberFact,
    },
    GraphTopology {
        old_vertices: NumberFact,
        new_vertices: NumberFact,
        old_edges: NumberFact,
        new_edges: NumberFact,
        vertex_permutation_len: NumberFact,
        edge_permutation_len: NumberFact,
    },
    GraphOrigins {
        vertices: NumberFact,
        edges: NumberFact,
        original_count: NumberFact,
        vertex_occurrences: NumberFact,
        edge_occurrences: NumberFact,
    },
    GraphProperty {
        domain: PropertyDomain,
        coverage: PropertyCoverage,
        domain_len: NumberFact,
        values_len: NumberFact,
        presence_len: NumberFact,
    },
    SourceTree {
        source_occurrences: NumberFact,
        nodes: NumberFact,
        parents_len: NumberFact,
        bitmap_bytes: NumberFact,
    },
    NaturalPair {
        left_bits: NumberFact,
        right_bits: NumberFact,
        left_limbs: NumberFact,
        right_limbs: NumberFact,
        output_bit_limit: NumberFact,
        output_slots: NumberFact,
        initialized_slots: NumberFact,
    },
    GraphEndpoints {
        declared_vertices: NumberFact,
        sources_len: NumberFact,
        targets_len: NumberFact,
    },
    GraphOriginColumn {
        carrier: GraphOriginCarrier,
        carrier_count: NumberFact,
        original_count: NumberFact,
        offsets_len: NumberFact,
        targets_len: NumberFact,
    },
    GraphReferenceColumn {
        kind: GraphReferenceKind,
        carrier_count: NumberFact,
        target_count: NumberFact,
        values_len: NumberFact,
        presence_len: NumberFact,
    },
}
