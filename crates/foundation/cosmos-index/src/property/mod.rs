//! 位置无关u64属性的登记与受控导出。

mod view;
mod source;
mod permutation;
mod migrate;
mod step;
#[cfg(test)]
mod contract;

pub use view::U64PropertyView;
pub use migrate::migrate_u64_property;
