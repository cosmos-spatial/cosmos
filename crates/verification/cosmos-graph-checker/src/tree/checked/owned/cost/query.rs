use cosmos_foundation::{Error,ErrorCode,Result};
/// 全部真实子查询依次完成，完整父加串行峰值；O(1)，无申请/共享写。
/// 任何未知或受检溢出为容量错误；不含宿主、动态块或机器栈。
pub fn owned_source_tree_checker_control_cost<K>()->Result<u64>{
 let size_error=Error::new(ErrorCode::RepresentationCapacityExceeded);
 let mut numeric=cosmos_graph_schema::owned_source_tree_schema_control_cost::<K>();
 let schema=numeric?;
 numeric=crate::source_tree_checker_control_cost::<K>(); let checker=numeric?;
 let mut checked=const{super::parent::check::<K>()};
 numeric=checked.ok_or(size_error); let parent=numeric?;
 checked=const{super::support::scalar::<K>()};
 numeric=checked.ok_or(size_error); let support=numeric?;
 let combined=combine_check(schema,checker,parent,support);
 combined
}
/// 实际组合接缝；完整逐值峰值与最终受检和，O(1)，无申请。
pub(super) fn combine_check(schema:u64,checker:u64,parent:u64,support:u64)->Result<u64>{
 let size_error=Error::new(ErrorCode::RepresentationCapacityExceeded);
 let mut child=schema;
 let mut larger=support>child; if larger{child=support;}
 larger=checker>child; if larger{child=checker;}
 let checked=parent.checked_add(child);let numeric=checked.ok_or(size_error);numeric
}
/// 全部真实子查询依次完成，完整父加串行峰值；O(1)，无申请/共享写。
/// 任何未知或受检溢出为容量错误；不含宿主、动态块或机器栈。
pub fn owned_source_tree_result_control_cost<K>()->Result<u64>{
 let size_error=Error::new(ErrorCode::RepresentationCapacityExceeded);
 let mut numeric=cosmos_runtime::shared_result_control_cost::<u64>();
 let runtime=numeric?;
 let mut checked=const{super::parent::result::<K>()};
 numeric=checked.ok_or(size_error); let parent=numeric?;
 checked=const{super::support::result::<K>()};
 numeric=checked.ok_or(size_error); let support=numeric?;
 let combined=combine_result(runtime,parent,support);
 combined
}
/// 实际组合接缝；完整逐值峰值与最终受检和，O(1)，无申请。
pub(super) fn combine_result(runtime:u64,parent:u64,support:u64)->Result<u64>{
 let size_error=Error::new(ErrorCode::RepresentationCapacityExceeded);
 let mut child=runtime;
 let larger=support>child; if larger{child=support;}
 let checked=parent.checked_add(child);let numeric=checked.ok_or(size_error);numeric
}
/// 全部真实子查询依次完成，完整父加串行峰值；O(1)，无申请/共享写。
/// 任何未知或受检溢出为容量错误；不含宿主、动态块或机器栈。
pub fn owned_source_tree_read_control_cost<K>()->Result<u64>{
 let size_error=Error::new(ErrorCode::RepresentationCapacityExceeded);
 let mut numeric=cosmos_graph_schema::owned_source_tree_schema_control_cost::<K>();
 let schema=numeric?;
 numeric=cosmos_memory::shared_query_control_cost::<u64>(); let memory=numeric?;
 let mut checked=const{super::parent::read::<K>()};
 numeric=checked.ok_or(size_error); let parent=numeric?;
 checked=const{super::support::read::<K>()};
 numeric=checked.ok_or(size_error); let support=numeric?;
 let combined=combine_read(schema,memory,parent,support);
 combined
}
/// 实际组合接缝；完整逐值峰值与最终受检和，O(1)，无申请。
pub(super) fn combine_read(schema:u64,memory:u64,parent:u64,support:u64)->Result<u64>{
 let size_error=Error::new(ErrorCode::RepresentationCapacityExceeded);
 let mut child=schema;
 let mut larger=support>child; if larger{child=support;}
 larger=memory>child; if larger{child=memory;}
 let checked=parent.checked_add(child);let numeric=checked.ok_or(size_error);numeric
}
