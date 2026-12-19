//! 静态场景的紧凑闭盒排序、候选枚举、规则和关联索引。签发方另行核对。
mod candidate;
mod directory;
mod requirement;
mod rule;

pub use candidate::{Bounds, Orders, enclosing};
pub use directory::incidence;
pub use requirement::SceneRequirement;
pub use rule::{Facts, SceneRule, index_rules, retain, select, sort_pairs};

use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};

fn capacity() -> Error { Error::new(ErrorCode::RepresentationCapacityExceeded) }
fn rejected() -> Error { Error::new(ErrorCode::CandidateRejected) }
fn observe(cancel: CancellationToken<'_>) -> Result<()> {
    if cancel.is_cancelled() { return Err(Error::new(ErrorCode::Cancelled)); }
    Ok(())
}
