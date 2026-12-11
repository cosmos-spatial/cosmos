//! 只读闭片段的水平截线及单调分支。

mod branch;
mod split;
mod workspace;

pub use branch::{HorizontalPoint, MonotoneBranch};
pub use split::split_horizontal;
pub use workspace::{HorizontalWorkspace, HorizontalWorkspaceCapacity};
