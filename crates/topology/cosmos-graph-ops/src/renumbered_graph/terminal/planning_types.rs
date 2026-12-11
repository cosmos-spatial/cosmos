//! 完整计划和账前有限进展；它们不是Runtime账本或存储准入凭据。
use cosmos_memory::{BufferLayout,SharedControlLayout};
use cosmos_graph_schema::DirectedRenumberedGraphLayout;
pub(super) struct EntryPlan{pub borrowed:u64,pub control:u64,pub dynamic_peak:u64,pub limit:u64}
pub(super) struct PlanningProgress{pub borrowed:Option<u64>,pub control:Option<u64>,pub dynamic_peak:Option<u64>,pub limit:Option<u64>}
pub(super) type WorkspacePlan=(BufferLayout<u64>,BufferLayout<u64>,BufferLayout<u8>,BufferLayout<u8>,BufferLayout<u8>,BufferLayout<u64>,BufferLayout<u64>,BufferLayout<u64>,BufferLayout<u64>,DirectedRenumberedGraphLayout,SharedControlLayout<u64>);
