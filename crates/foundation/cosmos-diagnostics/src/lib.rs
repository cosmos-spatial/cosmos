#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]

//! 有限自持事实的固定UTF-8形成器、safe终止报告及具名动态UCRT后端。

#[cfg(test)]
extern crate std;

#[cfg(not(all(target_os = "windows", target_arch = "x86_64", target_env = "msvc")))]
compile_error!("Diagnostics UCRT 只支持 x86_64-pc-windows-msvc");
#[cfg(target_feature = "crt-static")]
compile_error!("Diagnostics UCRT 要求动态 Release UCRT");

mod stderr_outcome;
mod ucrt;
mod cost;
mod facts;
mod record_kind;
mod formation_failure;
mod form_outcome;
mod report_outcome;
mod record;
mod terminal;
#[cfg(test)]
mod contract;

pub use stderr_outcome::StderrOutcome;
pub use ucrt::write::try_write_preformed_record;
pub use cost::query::stderr_backend_control_cost;
pub use facts::*;
pub use record_kind::RecordKind;
pub use formation_failure::FormationFailure;
pub use form_outcome::FormOutcome;
pub use report_outcome::ReportOutcome;
pub use record::form::{RECORD_CAPACITY, form_failure_record};
pub use terminal::report_terminal_failure;
pub use cost::record_query::{failure_record_control_cost, terminal_failure_report_control_cost};
