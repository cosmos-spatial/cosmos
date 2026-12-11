use super::super::{arithmetic::{sum,maximum},static_support::require_entry_cover,gate::require_supported};
use super::super::super::observation::{cost,Trace};
/// Disabled仍完整计价；全部支持先成功，0×None及非主导None拒绝。
pub(super) const fn delta()->Option<u64>{
 sum(&[(1,super::frames::entry()),(2,super::frames::terminal()),(1,cost::before()),(1,cost::after()),(1,super::frames::query()),
 (1,maximum(&[cost::cell_replace::<Trace>(),cost::advance(),cosmos_foundation::native_u64_checked_binary_control_cost(),cosmos_foundation::error_new_control_cost()]))])
}
pub(in crate::tree::owned::terminal) const fn require_test_cover<K>()->u64{
 assert!(!core::mem::needs_drop::<cosmos_diagnostics::TerminalFailureFacts>());assert!(!core::mem::needs_drop::<cosmos_diagnostics::ReportOutcome>());assert!(!core::mem::needs_drop::<Trace>());
 require_supported(sum(&[(1,Some(require_entry_cover::<K>())),(1,delta())]))
}
