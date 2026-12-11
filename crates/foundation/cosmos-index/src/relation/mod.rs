//! 一般有限关系的模块登记；不签发业务来源真实性或覆盖资格。

mod check;
mod offsets_step;
mod targets_step;
mod view;
#[cfg(test)]
mod contract;

pub use check::check_relation_structure;
pub use view::RelationView;
