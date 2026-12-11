#![deny(unsafe_code)]
#![deny(unsafe_op_in_unsafe_fn)]

//! 借用缓冲、固定 System 拥有存储与唯一初始化前缀。

mod buffer;
mod element;
mod layout;
mod loan;
mod owned;
mod prefix;
mod raw;
mod state;
mod bitmap;
mod bitmap_state;
mod lifo;
mod mark_outcome;
mod window;
mod shared;
mod scratch;
mod owned_loan_cost;
mod buffer_support_cost;

pub use buffer::Buffer;
pub use element::BufferElement;
pub use layout::BufferLayout;
pub use loan::LoanBuffer;
pub use owned::OwnedBuffer;
pub use owned_loan_cost::owned_loan_control_cost;
pub use buffer_support_cost::{buffer_layout_for_capacity_control_cost, buffer_layout_capacity_control_cost,
    buffer_layout_allocation_bytes_control_cost, loan_control_costs, LoanControlCosts,
    two_buffer_query_control_cost};
pub use raw::{owned_allocation_control_alignment, owned_allocation_control_size};
pub use scratch::{TypedScratch, typed_scratch_allocation_bytes};
pub use state::{Building, Frozen};
pub use bitmap::{Bitmap, bitmap_storage_bytes};
pub use bitmap_state::{Dirty, Ready};
pub use lifo::Lifo;
pub use mark_outcome::MarkOutcome;
pub use window::{read_window, write_window, split_window};
pub use shared::{PreparedControl, SharedControlLayout, UniqueShared, SharedBuffer, shared_attach_control_cost, shared_query_control_cost, shared_query_planning_control_cost, shared_attach_query_planning_control_cost, shared_control_layout_control_cost};
