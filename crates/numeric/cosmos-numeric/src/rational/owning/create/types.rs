//! 本次调用的值型事实、不可变预算及单一失败通道；均不签发数值资格。
use cosmos_foundation::Error;
use cosmos_diagnostics::{Module, Site, Position, Trigger};

pub(super) struct RationalCreationInputFacts {
    pub(super) numerator_bits: Option<u64>,
    pub(super) numerator_limbs: Option<u64>,
    pub(super) denominator_bits: Option<u64>,
    pub(super) denominator_limbs: Option<u64>,
}
pub(super) struct RationalCreationPlanningFacts {
    pub(super) borrowed: Option<u64>,
    pub(super) control: Option<u64>,
    pub(super) dynamic_peak: Option<u64>,
    pub(super) reserved: Option<u64>,
    pub(super) limit: Option<u64>,
}
pub(super) struct RationalCreationBudget {
    pub(super) borrowed: u64,
    pub(super) control: u64,
    pub(super) dynamic_peak: u64,
    pub(super) reserved: u64,
    pub(super) limit: u64,
}
pub(super) struct RationalCreationFailure {
    pub(super) error: Error,
    pub(super) module: Module,
    pub(super) site: Site,
    pub(super) position: Position,
    pub(super) trigger: Trigger,
}
pub(super) type CreationResult<T> = core::result::Result<T, RationalCreationFailure>;
