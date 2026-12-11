use super::{NumberFact, LedgerStateFact, SnapshotMoment};

/// 同次调用的可靠资源投影；不读取或修改 Runtime，也不授予账目权限。
/// Planned 的载荷与 WorkingSetPlan 的动态峰值保持不同含义；未知不填零。
#[derive(Debug, Eq, PartialEq)]
pub enum Resource {
    Unavailable,
    NotApplicable,
    Planned {
        borrowed: NumberFact,
        control: NumberFact,
        payload: NumberFact,
        reserved: NumberFact,
        limit: NumberFact,
    },
    Observed {
        state: LedgerStateFact,
        moment: SnapshotMoment,
        borrowed: u64,
        control: u64,
        used: u64,
        pending: u64,
        reserved: u64,
        high_water: u64,
        limit: u64,
        current_request: NumberFact,
    },
    WorkingSetPlan {
        borrowed: NumberFact,
        control: NumberFact,
        dynamic_peak: NumberFact,
        reserved: NumberFact,
        limit: NumberFact,
    },
    ObservedWithPlan {
        state: LedgerStateFact,
        moment: SnapshotMoment,
        borrowed: u64,
        control: u64,
        used: u64,
        pending: u64,
        reserved: u64,
        high_water: u64,
        limit: u64,
        current_request: NumberFact,
        planned_dynamic_peak: NumberFact,
    },
}
