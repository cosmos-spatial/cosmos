//! 完整阶段Evidence只含有限值；Pending和Prepared不逃出受控宿主。
use cosmos_foundation::{Error,Result};
use cosmos_runtime::LedgerSnapshot;
use super::super::trace::Trace;
pub(in crate::renumbered_graph::terminal::contract) struct GreenWork{pub selected:Error,pub ready:LedgerSnapshot,pub terminal:LedgerSnapshot}
pub(in crate::renumbered_graph::terminal::contract) struct GreenEvidence{pub work:GreenWork,pub final_snapshot:LedgerSnapshot,pub trace:Trace}
pub(in crate::renumbered_graph::terminal::contract) type Settlement=(Result<()>,LedgerSnapshot);
