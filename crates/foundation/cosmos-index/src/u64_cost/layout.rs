//! 既有局部名称只绑定 Memory 的真实来源；不保留第二公式或费用参数 adapter。

pub(crate) use cosmos_memory::{buffer_layout_for_capacity_control_cost as compute,
    buffer_layout_capacity_control_cost as capacity_query,
    buffer_layout_allocation_bytes_control_cost as allocation_query};
