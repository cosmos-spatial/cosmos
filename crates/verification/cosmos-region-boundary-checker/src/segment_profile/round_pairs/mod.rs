//! 独立闭支撑缓冲的跨侧净距、同批普通交与闭材料连通分量。

mod boxes;
mod components;
mod connectivity;
mod contact;
mod contact_result;
mod contacts;
mod dimension;
mod distance;
mod entry;
mod forest;
mod freeze;
mod group_result;
mod result;

pub use components::{publish_round_support_components, publish_round_support_interior_components};
pub use connectivity::RoundSupportConnectivity;
pub use contact_result::{RoundSupportContact, RoundSupportContacts};
pub use contacts::publish_round_support_contacts;
pub use entry::publish_round_support_clearances;
pub(crate) use entry::counts as round_counts;
pub use group_result::RoundSupportComponents;
pub use result::{RoundSupportClearance, RoundSupportClearances};
