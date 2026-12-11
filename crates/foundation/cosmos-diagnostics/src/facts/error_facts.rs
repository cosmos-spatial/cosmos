use super::MissingFact;

/// 保持原 Error；缺失解释只用于相应原字段为 None 的情形。
/// 全部字段自持，无分配、外部借用或并发状态，值操作为 O(1)。
#[derive(Debug, Eq, PartialEq)]
pub struct ErrorFacts {
    pub error: cosmos_foundation::Error,
    pub stage_if_absent: MissingFact,
    pub index_if_absent: MissingFact,
}
