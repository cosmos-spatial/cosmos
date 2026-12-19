//! 只生成直线与真边的根和截面候选。无需访问已发布对象的内部布局。
mod kernel;
mod mark;
mod roots;
mod sweep;
pub use kernel::Receiver;
pub use mark::Mark;
pub use roots::roots;
pub use sweep::{Candidate,Root,sweep};
