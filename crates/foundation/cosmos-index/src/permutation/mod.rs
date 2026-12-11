//! 双域排列的登记和受控导出；工作标记不进入成功视图。

mod view;
mod check;
#[cfg(test)]
mod contract;

pub use view::PermutationView;
pub use check::check_permutation;
