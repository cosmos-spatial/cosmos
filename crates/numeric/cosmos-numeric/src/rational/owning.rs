//! 独立有理拥有的职责登记与受控导出。
mod prepare;
mod workspace;
mod pack;
mod sealed;
mod cost;
mod create;
pub use prepare::prepare_rational_result;
pub use sealed::{PreparedRational, Rational};
pub use cost::rational_owning_control_cost;
pub use create::{create_rational_from_i128, create_rational_from_i128_with_cancellation};
