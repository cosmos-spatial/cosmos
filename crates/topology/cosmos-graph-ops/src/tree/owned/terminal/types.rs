//! 同次规划的有限事实；Option只代表实际已取得，非准入权威。
use super::super::plan::OwnedPlan;
pub(super) struct TreeShapeFacts{pub(super) source_count:Option<u64>,pub(super) node_count:Option<u64>,pub(super) parent_count:Option<u64>,pub(super) bitmap_bytes:Option<u64>}
pub(super) struct TreeResourceFacts{pub(super) borrowed:Option<u64>,pub(super) control:Option<u64>,pub(super) dynamic_peak:Option<u64>,pub(super) reserved:Option<u64>,pub(super) limit:Option<u64>}
pub(super) struct TreePlanningProgress{pub(super) input:TreeShapeFacts,pub(super) resource:TreeResourceFacts}
pub(super) struct TreeResources{pub(super) borrowed:u64,pub(super) control:u64,pub(super) dynamic_peak:u64,pub(super) reserved:u64,pub(super) limit:u64}
pub(super) struct TreeEntryPlan{pub(super) work:OwnedPlan,pub(super) resources:TreeResources}
/// 九个标量均尚未取得；O(1)，无ledger或申请。
pub(super) fn new_planning_progress()->TreePlanningProgress{
 TreePlanningProgress{input:TreeShapeFacts{source_count:None,node_count:None,parent_count:None,bitmap_bytes:None},
 resource:TreeResourceFacts{borrowed:None,control:None,dynamic_peak:None,reserved:None,limit:None}}
}
