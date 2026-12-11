//! 实际缓冲接口的 const 控制费用；只登记模块和受控导出。

mod arithmetic;
mod layout;
mod loan;
mod record;
mod two_buffer_query;

pub use layout::{buffer_layout_for_capacity_control_cost, buffer_layout_capacity_control_cost,
    buffer_layout_allocation_bytes_control_cost};
pub use loan::loan_control_costs;
pub use record::LoanControlCosts;
pub use two_buffer_query::two_buffer_query_control_cost;

#[cfg(test)]
mod contract;
