use super::NumberFact;

/// 提供者直接观察的失败检查；不能仅凭错误码猜测具体溢出或申请。
#[derive(Debug, Eq, PartialEq)]
pub enum Trigger {
    Unavailable,
    NotApplicable,
    CheckedAddOverflow { left: u64, right: u64 },
    CheckedMultiplyOverflow { left: u64, right: u64 },
    BitCapacity { actual: NumberFact, allowed: NumberFact },
    SlotCapacity { actual: NumberFact, allowed: NumberFact },
    ElementCount { actual: NumberFact, allowed: NumberFact },
    ByteBudget { requested: NumberFact, available: NumberFact },
    AllocationRequest { bytes: NumberFact },
    CandidateCheck,
    ZeroDivisor,
    CoordinateRange { x: i64, y: i64, axis_limit: u64 },
}
