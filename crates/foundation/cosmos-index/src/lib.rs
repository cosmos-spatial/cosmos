#![no_std]
#![forbid(unsafe_code)]

//! 固定具体域、调用内标记/前沿及精确整数键索引、查询和扫描。
//! 不签发任意旁列关联或独立结构资格。

mod cost;
mod domain;
mod domain_marks;
mod domain_range;
mod frontier;
mod position;
mod group_offsets;
mod merge_cursor;
mod prefix_offsets;
mod sorted_indices;
mod stable_sort;
mod u64_common;
mod u64_search;
mod u64_source;
#[macro_use]
mod u64_cost;
mod permutation;
mod permutation_cost;
mod relation;
mod relation_cost;
mod property;
mod property_cost;
mod schema_support_cost;
mod loan_write_support_cost;
mod bitmap_support_cost;
#[cfg(test)]
mod u64_steps_contract;

pub use cost::traversal_control_cost;
pub use domain::Domain;
pub use domain_marks::DomainMarks;
pub use domain_range::DomainRange;
pub use frontier::Frontier;
pub use position::Position;
pub use group_offsets::group_offsets;
pub use prefix_offsets::prefix_offsets;
pub use sorted_indices::SortedIndices;
pub use stable_sort::stable_sort;
pub use u64_source::U64KeySource;
pub use u64_cost::{u64_index_control_cost, u64_index_static_control_cost};
pub use u64_cost::u64_source_preflight_control_cost;
pub use permutation::{PermutationView, check_permutation};
pub use permutation_cost::permutation_control_cost;
pub use permutation_cost::{PermutationReadSupportCosts, permutation_read_support_costs};
pub use relation::{RelationView, check_relation_structure};
pub use relation_cost::relation_control_cost;
pub use property::{U64PropertyView, migrate_u64_property};
pub use property_cost::u64_property_control_cost;
pub use schema_support_cost::{U64SchemaSupportCosts, u64_schema_support_costs};
pub use loan_write_support_cost::{U64LoanWriteSupportCosts, u64_loan_write_support_costs};
pub use bitmap_support_cost::{U8BitmapCheckSupportCosts, u8_bitmap_check_support_costs};

pub use permutation_cost::permutation_to_old_control_cost;
