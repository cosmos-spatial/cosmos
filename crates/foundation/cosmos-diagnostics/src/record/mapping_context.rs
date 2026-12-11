//! 补充事实的有限静态映射；携带载荷的变体只按引用忽略载荷。

use crate::facts::*;
use super::{storage::EnumText, text::*};

/// 穷尽返回静态中文和限定名；时间及额外空间 O(1)，无运行期初始化。
pub(crate) fn map_property_domain(value: PropertyDomain) -> EnumText {
    match value {
        PropertyDomain::Vertex => EnumText { chinese: VERTEX_ZH, qualified: PROPERTY_DOMAIN_VERTEX_Q },
        PropertyDomain::Edge => EnumText { chinese: EDGE_ZH, qualified: PROPERTY_DOMAIN_EDGE_Q },
    }
}

/// 穷尽返回静态中文和限定名；时间及额外空间 O(1)，无运行期初始化。
pub(crate) fn map_property_coverage(value: PropertyCoverage) -> EnumText {
    match value {
        PropertyCoverage::Full => EnumText { chinese: PROPERTY_COVERAGE_FULL_ZH, qualified: PROPERTY_COVERAGE_FULL_Q },
        PropertyCoverage::Partial => EnumText { chinese: PROPERTY_COVERAGE_PARTIAL_ZH, qualified: PROPERTY_COVERAGE_PARTIAL_Q },
    }
}

/// 穷尽返回静态中文和限定名；时间及额外空间 O(1)，无运行期初始化。
pub(crate) fn map_ledger_state(value: LedgerStateFact) -> EnumText {
    match value {
        LedgerStateFact::Open => EnumText { chinese: LEDGER_STATE_FACT_OPEN_ZH, qualified: LEDGER_STATE_FACT_OPEN_Q },
        LedgerStateFact::Sealed => EnumText { chinese: LEDGER_STATE_FACT_SEALED_ZH, qualified: LEDGER_STATE_FACT_SEALED_Q },
        LedgerStateFact::ClosedWithResult => EnumText { chinese: LEDGER_STATE_FACT_CLOSED_WITH_RESULT_ZH, qualified: LEDGER_STATE_FACT_CLOSED_WITH_RESULT_Q },
    }
}

/// 穷尽返回静态中文和限定名；时间及额外空间 O(1)，无运行期初始化。
pub(crate) fn map_snapshot_moment(value: SnapshotMoment) -> EnumText {
    match value {
        SnapshotMoment::AtFailure => EnumText { chinese: SNAPSHOT_MOMENT_AT_FAILURE_ZH, qualified: SNAPSHOT_MOMENT_AT_FAILURE_Q },
        SnapshotMoment::AfterCleanup => EnumText { chinese: SNAPSHOT_MOMENT_AFTER_CLEANUP_ZH, qualified: SNAPSHOT_MOMENT_AFTER_CLEANUP_Q },
    }
}

/// 穷尽返回静态中文和限定名；时间及额外空间 O(1)，无运行期初始化。
pub(crate) fn map_graph_origin_carrier(value: GraphOriginCarrier) -> EnumText {
    match value {
        GraphOriginCarrier::Vertex => EnumText { chinese: VERTEX_ZH, qualified: GRAPH_ORIGIN_CARRIER_VERTEX_Q },
        GraphOriginCarrier::Edge => EnumText { chinese: EDGE_ZH, qualified: GRAPH_ORIGIN_CARRIER_EDGE_Q },
    }
}

/// 穷尽返回静态中文和限定名；时间及额外空间 O(1)，无运行期初始化。
pub(crate) fn map_graph_reference_kind(value: GraphReferenceKind) -> EnumText {
    match value {
        GraphReferenceKind::EdgeToVertexFull => EnumText { chinese: GRAPH_REFERENCE_KIND_EDGE_TO_VERTEX_FULL_ZH, qualified: GRAPH_REFERENCE_KIND_EDGE_TO_VERTEX_FULL_Q },
        GraphReferenceKind::VertexToEdgePartial => EnumText { chinese: GRAPH_REFERENCE_KIND_VERTEX_TO_EDGE_PARTIAL_ZH, qualified: GRAPH_REFERENCE_KIND_VERTEX_TO_EDGE_PARTIAL_Q },
    }
}

/// 穷尽返回静态中文和限定名；时间及额外空间 O(1)，无运行期初始化。
pub(crate) fn map_trigger(value: &Trigger) -> EnumText {
    match value {
        Trigger::Unavailable => EnumText { chinese: UNAVAILABLE, qualified: TRIGGER_UNAVAILABLE_Q },
        Trigger::NotApplicable => EnumText { chinese: NOT_APPLICABLE, qualified: TRIGGER_NOT_APPLICABLE_Q },
        Trigger::CheckedAddOverflow { .. } => EnumText { chinese: TRIGGER_CHECKED_ADD_OVERFLOW_ZH, qualified: TRIGGER_CHECKED_ADD_OVERFLOW_Q },
        Trigger::CheckedMultiplyOverflow { .. } => EnumText { chinese: TRIGGER_CHECKED_MULTIPLY_OVERFLOW_ZH, qualified: TRIGGER_CHECKED_MULTIPLY_OVERFLOW_Q },
        Trigger::BitCapacity { .. } => EnumText { chinese: TRIGGER_BIT_CAPACITY_ZH, qualified: TRIGGER_BIT_CAPACITY_Q },
        Trigger::SlotCapacity { .. } => EnumText { chinese: TRIGGER_SLOT_CAPACITY_ZH, qualified: TRIGGER_SLOT_CAPACITY_Q },
        Trigger::ElementCount { .. } => EnumText { chinese: TRIGGER_ELEMENT_COUNT_ZH, qualified: TRIGGER_ELEMENT_COUNT_Q },
        Trigger::ByteBudget { .. } => EnumText { chinese: TRIGGER_BYTE_BUDGET_ZH, qualified: TRIGGER_BYTE_BUDGET_Q },
        Trigger::AllocationRequest { .. } => EnumText { chinese: TRIGGER_ALLOCATION_REQUEST_ZH, qualified: TRIGGER_ALLOCATION_REQUEST_Q },
        Trigger::CandidateCheck => EnumText { chinese: TRIGGER_CANDIDATE_CHECK_ZH, qualified: TRIGGER_CANDIDATE_CHECK_Q },
        Trigger::ZeroDivisor => EnumText { chinese: TRIGGER_ZERO_DIVISOR_ZH, qualified: TRIGGER_ZERO_DIVISOR_Q },
        Trigger::CoordinateRange { .. } => EnumText { chinese: TRIGGER_COORDINATE_RANGE_ZH, qualified: TRIGGER_COORDINATE_RANGE_Q },
    }
}

/// 穷尽返回静态中文和限定名；时间及额外空间 O(1)，无运行期初始化。
pub(crate) fn map_input(value: &Input) -> EnumText {
    match value {
        Input::Unavailable => EnumText { chinese: UNAVAILABLE, qualified: INPUT_UNAVAILABLE_Q },
        Input::NotApplicable => EnumText { chinese: NOT_APPLICABLE, qualified: INPUT_NOT_APPLICABLE_Q },
        Input::PointSet { .. } => EnumText { chinese: INPUT_POINT_SET_ZH, qualified: INPUT_POINT_SET_Q },
        Input::GraphTopology { .. } => EnumText { chinese: INPUT_GRAPH_TOPOLOGY_ZH, qualified: INPUT_GRAPH_TOPOLOGY_Q },
        Input::GraphOrigins { .. } => EnumText { chinese: INPUT_GRAPH_ORIGINS_ZH, qualified: INPUT_GRAPH_ORIGINS_Q },
        Input::GraphProperty { .. } => EnumText { chinese: INPUT_GRAPH_PROPERTY_ZH, qualified: INPUT_GRAPH_PROPERTY_Q },
        Input::SourceTree { .. } => EnumText { chinese: INPUT_SOURCE_TREE_ZH, qualified: INPUT_SOURCE_TREE_Q },
        Input::NaturalPair { .. } => EnumText { chinese: INPUT_NATURAL_PAIR_ZH, qualified: INPUT_NATURAL_PAIR_Q },
        Input::GraphEndpoints { .. } => EnumText { chinese: INPUT_GRAPH_ENDPOINTS_ZH, qualified: INPUT_GRAPH_ENDPOINTS_Q },
        Input::GraphOriginColumn { .. } => EnumText { chinese: INPUT_GRAPH_ORIGIN_COLUMN_ZH, qualified: INPUT_GRAPH_ORIGIN_COLUMN_Q },
        Input::GraphReferenceColumn { .. } => EnumText { chinese: INPUT_GRAPH_REFERENCE_COLUMN_ZH, qualified: INPUT_GRAPH_REFERENCE_COLUMN_Q },
    }
}

/// 穷尽返回静态中文和限定名；时间及额外空间 O(1)，无运行期初始化。
pub(crate) fn map_resource(value: &Resource) -> EnumText {
    match value {
        Resource::Unavailable => EnumText { chinese: UNAVAILABLE, qualified: RESOURCE_UNAVAILABLE_Q },
        Resource::NotApplicable => EnumText { chinese: NOT_APPLICABLE, qualified: RESOURCE_NOT_APPLICABLE_Q },
        Resource::Planned { .. } => EnumText { chinese: RESOURCE_PLANNED_ZH, qualified: RESOURCE_PLANNED_Q },
        Resource::Observed { .. } => EnumText { chinese: RESOURCE_OBSERVED_ZH, qualified: RESOURCE_OBSERVED_Q },
        Resource::WorkingSetPlan { .. } => EnumText { chinese: RESOURCE_WORKING_SET_PLAN_ZH, qualified: RESOURCE_WORKING_SET_PLAN_Q },
        Resource::ObservedWithPlan { .. } => EnumText { chinese: RESOURCE_OBSERVED_WITH_PLAN_ZH, qualified: RESOURCE_OBSERVED_WITH_PLAN_Q },
    }
}
