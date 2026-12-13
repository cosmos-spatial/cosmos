//! 有向圆弧路径的逐图净距证据。发布权归独立检查侧。

mod construct;
mod evidence;
mod nearest;
mod exact;
mod objective;
mod source;

pub use source::CircularSource;
pub use nearest::directions;

pub use construct::{build_chart, source_chart};
pub use evidence::{Candidate, Chart, CircleTraversal, Form, OCCURRENCES, Query, Root, validate_source};
pub use exact::{Exact, Signs};
pub(crate) use exact::expand;
pub(crate) use objective::sign as sign_nested;
