//! 场景桥接。只移交内核明确覆盖的同一份取消状态。
use crate::{AlgebraicNearestPoints, CancellationToken, Result, SceneObject, SceneReport, SceneRule};

pub fn query(
    objects: &[SceneObject<'_>], rules: &[SceneRule], radius: u64, outer: u64, cancel: CancellationToken<'_>,
) -> Result<SceneReport> {
    crate::relations::scene::query_with_outer(objects, rules, radius, cancel, super::with_state_covered(outer, cancel)?)
}

pub fn witness(
    report: &SceneReport, index: usize, boundary: bool, outer: u64, cancel: CancellationToken<'_>,
) -> Result<Option<AlgebraicNearestPoints>> {
    report.witness_with_outer(index, boundary, cancel, super::with_state_covered(outer, cancel)?)
}
