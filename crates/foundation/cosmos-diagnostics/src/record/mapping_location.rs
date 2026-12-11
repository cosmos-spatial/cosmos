//! 操作、模块与定位的穷尽静态映射；不保存或复制事实载荷。

use crate::facts::*;
use super::{storage::EnumText, text::*};

/// 穷尽返回静态中文和限定名；时间及额外空间 O(1)，无运行期初始化。
pub(crate) fn map_operation(value: Operation) -> EnumText {
    match value {
        Operation::GraphRenumbering => EnumText { chinese: OPERATION_GRAPH_RENUMBERING_ZH, qualified: OPERATION_GRAPH_RENUMBERING_Q },
        Operation::SourceTree => EnumText { chinese: OPERATION_SOURCE_TREE_ZH, qualified: OPERATION_SOURCE_TREE_Q },
        Operation::RationalNormalize => EnumText { chinese: OPERATION_RATIONAL_NORMALIZE_ZH, qualified: OPERATION_RATIONAL_NORMALIZE_Q },
        Operation::RationalCompare => EnumText { chinese: OPERATION_RATIONAL_COMPARE_ZH, qualified: OPERATION_RATIONAL_COMPARE_Q },
        Operation::NaturalSquare => EnumText { chinese: OPERATION_NATURAL_SQUARE_ZH, qualified: OPERATION_NATURAL_SQUARE_Q },
        Operation::RationalSquare => EnumText { chinese: OPERATION_RATIONAL_SQUARE_ZH, qualified: OPERATION_RATIONAL_SQUARE_Q },
        Operation::PointCreate => EnumText { chinese: OPERATION_POINT_CREATE_ZH, qualified: OPERATION_POINT_CREATE_Q },
        Operation::PointSetBuild => EnumText { chinese: OPERATION_POINT_SET_BUILD_ZH, qualified: OPERATION_POINT_SET_BUILD_Q },
        Operation::PointSetRead => EnumText { chinese: OPERATION_POINT_SET_READ_ZH, qualified: OPERATION_POINT_SET_READ_Q },
        Operation::PointSetBoolean => EnumText { chinese: OPERATION_POINT_SET_BOOLEAN_ZH, qualified: OPERATION_POINT_SET_BOOLEAN_Q },
    }
}

/// 穷尽返回静态中文和限定名；时间及额外空间 O(1)，无运行期初始化。
pub(crate) fn map_site(value: Site) -> EnumText {
    match value {
        Site::Unavailable => EnumText { chinese: UNAVAILABLE, qualified: SITE_UNAVAILABLE_Q },
        Site::InputPreparation => EnumText { chinese: SITE_INPUT_PREPARATION_ZH, qualified: SITE_INPUT_PREPARATION_Q },
        Site::ResourcePlanning => EnumText { chinese: SITE_RESOURCE_PLANNING_ZH, qualified: SITE_RESOURCE_PLANNING_Q },
        Site::ResourceAdmission => EnumText { chinese: SITE_RESOURCE_ADMISSION_ZH, qualified: SITE_RESOURCE_ADMISSION_Q },
        Site::Construction => EnumText { chinese: SITE_CONSTRUCTION_ZH, qualified: SITE_CONSTRUCTION_Q },
        Site::Validation => EnumText { chinese: SITE_VALIDATION_ZH, qualified: SITE_VALIDATION_Q },
        Site::Commit => EnumText { chinese: SITE_COMMIT_ZH, qualified: SITE_COMMIT_Q },
        Site::ResultRead => EnumText { chinese: SITE_RESULT_READ_ZH, qualified: SITE_RESULT_READ_Q },
        Site::Cleanup => EnumText { chinese: SITE_CLEANUP_ZH, qualified: SITE_CLEANUP_Q },
    }
}

/// 穷尽返回静态中文和限定名；时间及额外空间 O(1)，无运行期初始化。
pub(crate) fn map_position(value: &Position) -> EnumText {
    match value {
        Position::Unavailable => EnumText { chinese: UNAVAILABLE, qualified: POSITION_UNAVAILABLE_Q },
        Position::NotApplicable => EnumText { chinese: NOT_APPLICABLE, qualified: POSITION_NOT_APPLICABLE_Q },
        Position::GraphVertex(..) => EnumText { chinese: POSITION_GRAPH_VERTEX_ZH, qualified: POSITION_GRAPH_VERTEX_Q },
        Position::GraphEdge(..) => EnumText { chinese: POSITION_GRAPH_EDGE_ZH, qualified: POSITION_GRAPH_EDGE_Q },
        Position::OriginalOccurrence(..) => EnumText { chinese: POSITION_ORIGINAL_OCCURRENCE_ZH, qualified: POSITION_ORIGINAL_OCCURRENCE_Q },
        Position::TreeNode(..) => EnumText { chinese: POSITION_TREE_NODE_ZH, qualified: POSITION_TREE_NODE_Q },
        Position::NumericLimb(..) => EnumText { chinese: POSITION_NUMERIC_LIMB_ZH, qualified: POSITION_NUMERIC_LIMB_Q },
        Position::ResultIndex(..) => EnumText { chinese: POSITION_RESULT_INDEX_ZH, qualified: POSITION_RESULT_INDEX_Q },
        Position::SignedResultIndex(..) => EnumText { chinese: POSITION_RESULT_INDEX_ZH, qualified: POSITION_SIGNED_RESULT_INDEX_Q },
    }
}

/// 穷尽返回静态中文和限定名；时间及额外空间 O(1)，无运行期初始化。
pub(crate) fn map_publication(value: Publication) -> EnumText {
    match value {
        Publication::Unavailable => EnumText { chinese: UNAVAILABLE, qualified: PUBLICATION_UNAVAILABLE_Q },
        Publication::NotPublished => EnumText { chinese: PUBLICATION_NOT_PUBLISHED_ZH, qualified: PUBLICATION_NOT_PUBLISHED_Q },
        Publication::Published => EnumText { chinese: PUBLICATION_PUBLISHED_ZH, qualified: PUBLICATION_PUBLISHED_Q },
    }
}

/// 穷尽返回静态中文和限定名；时间及额外空间 O(1)，无运行期初始化。
pub(crate) fn map_cleanup(value: &Cleanup) -> EnumText {
    match value {
        Cleanup::Unavailable => EnumText { chinese: UNAVAILABLE, qualified: CLEANUP_UNAVAILABLE_Q },
        Cleanup::NotStarted => EnumText { chinese: CLEANUP_NOT_STARTED_ZH, qualified: CLEANUP_NOT_STARTED_Q },
        Cleanup::InProgress => EnumText { chinese: CLEANUP_IN_PROGRESS_ZH, qualified: CLEANUP_IN_PROGRESS_Q },
        Cleanup::NoStorageAcquired => EnumText { chinese: CLEANUP_NO_STORAGE_ACQUIRED_ZH, qualified: CLEANUP_NO_STORAGE_ACQUIRED_Q },
        Cleanup::Completed => EnumText { chinese: CLEANUP_COMPLETED_ZH, qualified: CLEANUP_COMPLETED_Q },
        Cleanup::ErrorReturned(..) => EnumText { chinese: CLEANUP_ERROR_RETURNED_ZH, qualified: CLEANUP_ERROR_RETURNED_Q },
    }
}

/// 模块名仅来自闭合集合；无任意路径或文本入口。
pub(crate) fn map_module(value: Module) -> &'static [u8] {
    match value {
        Module::Unavailable => UNAVAILABLE,
        Module::Base => MODULE_BASE,
        Module::Memory => MODULE_MEMORY,
        Module::Runtime => MODULE_RUNTIME,
        Module::Index => MODULE_INDEX,
        Module::GraphSchema => MODULE_GRAPHSCHEMA,
        Module::GraphProducer => MODULE_GRAPHPRODUCER,
        Module::GraphChecker => MODULE_GRAPHCHECKER,
        Module::GraphOps => MODULE_GRAPHOPS,
        Module::Numeric => MODULE_NUMERIC,
        Module::PointSet => MODULE_POINT_SET,
    }
}
