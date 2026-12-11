use cosmos_foundation::{Error,ErrorCode,Result};

use super::parent;
/// 全部真实子查询依次执行；完整新父加严格串行峰值，未知及溢出为容量错误。
/// O(1)时间/控制，无申请/共享写；不含调用宿主、输入、动态块或机器栈。
pub fn owned_source_tree_operation_control_cost<K>() -> Result<u64> {
    let size_error=Error::new(ErrorCode::RepresentationCapacityExceeded);
    let mut numeric=crate::source_tree_build_checked_control_cost::<K>();
    let old=numeric?;
    numeric=cosmos_graph_producer::owned_source_tree_producer_control_cost::<K>();
    let producer=numeric?;
    numeric=cosmos_graph_checker::owned_source_tree_checker_control_cost::<K>();
    let checker=numeric?;
    numeric=cosmos_graph_checker::owned_source_tree_result_control_cost::<K>();
    let result=numeric?;
    numeric=cosmos_runtime::resource_entry_control_cost::<u64>();
    let entry=numeric?;
    let mut checked=const { parent::compute::<K>() };
    numeric=checked.ok_or(size_error);
    let parent=numeric?;
    checked=const { scalar::<K>() };
    numeric=checked.ok_or(size_error);
    let support=numeric?;
    let combined=combine(old,producer,checker,result,entry,parent,support);
    combined
}
/// 实际组合接缝；逐子值取最大，最终加法受检，拒绝溢出；O(1)，无申请。
pub(super) fn combine(old:u64,producer:u64,checker:u64,result:u64,entry:u64,parent:u64,support:u64)->Result<u64>{
    let size_error=Error::new(ErrorCode::RepresentationCapacityExceeded);
    let mut child=old;
    let mut larger=support>child;
    if larger {child=support;}
    larger=producer>child;
    if larger {child=producer;}
    larger=checker>child;
    if larger {child=checker;}
    larger=result>child;
    if larger {child=result;}
    larger=entry>child;
    if larger {child=entry;}
    let checked=parent.checked_add(child);
    let numeric=checked.ok_or(size_error);
    numeric
}
/// 新combine的标量支持取真实schema记录，已由所列schema/旧链覆盖，不填伪零。
const fn scalar<K>()->Option<u64>{match cosmos_index::u64_schema_support_costs::<K,K>(){Some(value)=>Some(value.scalar),None=>None}}
