use crate::test_modules::fragment_candidates_support::with_measured_candidates_with_limit;
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{ContourInput, FragmentCandidates};

/// 发布用例包含双字输入。只扩展本测试入口的数值许可，沿用同一候选构造及验收链。
pub(crate) fn with_measured_candidates(
    contours: &[ContourInput<'_, '_, '_>],
    cancel: CancellationToken<'_>,
    check: impl FnOnce(&FragmentCandidates<'_, '_, '_, '_, '_>),
) -> Result<()> {
    with_measured_candidates_with_limit(contours, 64, cancel, check)
}
