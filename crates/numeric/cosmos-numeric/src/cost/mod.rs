//! 完整源码对象控制费用；仅登记模块和受控导出。

pub(crate) mod arithmetic;
pub(crate) mod standard;
pub(crate) mod common;
mod natural;
mod compare;
mod capacity;
mod accessors;
mod query;
mod addition;
mod addition_standard;
mod addition_query;
mod subtraction;
mod subtraction_query;
mod left_shift;
mod left_shift_query;
mod multiplication;
mod multiplication_query;
mod division;
mod division_query;
mod gcd;
mod gcd_query;
mod square_root;
mod square_root_query;
mod integer;
mod integer_query;
mod i128_input;
mod i128_input_query;
pub(crate) use i128_input_query::i128_input_control_cost;
mod rational_normalization;
mod rational_normalization_query;
mod rational_comparison;
mod rational_comparison_query;
#[cfg(test)]
pub(crate) mod rational_comparison_contract;
#[cfg(test)]
pub(crate) mod rational_normalization_contract;

pub use query::natural_representation_control_cost;
pub use addition_query::natural_addition_control_cost;
pub use subtraction_query::natural_subtraction_control_cost;
pub use left_shift_query::natural_left_shift_control_cost;
pub use multiplication_query::natural_multiplication_control_cost;
pub use division_query::natural_division_control_cost;
pub use gcd_query::natural_gcd_control_cost;
pub use square_root_query::natural_square_root_control_cost;
pub use integer_query::integer_representation_control_cost;
pub use rational_normalization_query::rational_normalization_control_cost;
pub use rational_comparison_query::rational_comparison_control_cost;

#[cfg(test)]
mod integer_contract;

#[cfg(test)]
pub(crate) mod square_root_contract;

#[cfg(test)]
pub(crate) mod gcd_contract;

#[cfg(test)]
pub(crate) mod division_contract;

#[cfg(test)]
pub(crate) mod contract;
#[cfg(test)]
pub(crate) mod addition_contract;
#[cfg(test)]
pub(crate) mod subtraction_contract;
#[cfg(test)]
pub(crate) mod left_shift_contract;
#[cfg(test)]
pub(crate) mod multiplication_contract;
mod rational_square;
mod rational_square_query;
pub use rational_square_query::rational_square_control_cost;
#[cfg(test)]
pub(crate) mod rational_square_contract;
mod word_arithmetic;
pub use word_arithmetic::rational_word_arithmetic_control_cost;
