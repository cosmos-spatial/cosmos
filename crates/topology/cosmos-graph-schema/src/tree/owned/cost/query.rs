use cosmos_foundation::{Error,ErrorCode,Result};

use super::parent;
/// 全部真实子查询依次执行；完整新父加严格串行峰值，未知及溢出为容量错误。
/// O(1)时间/控制，无申请/共享写；不含调用宿主、输入、动态块或机器栈。
pub fn owned_source_tree_schema_control_cost<K>() -> Result<u64> {
    let size_error=Error::new(ErrorCode::RepresentationCapacityExceeded);
    let mut numeric=crate::source_tree_schema_control_cost::<K>();
    let schema=numeric?;
    let mut checked=const { parent::compute::<K>() };
    numeric=checked.ok_or(size_error);
    let parent=numeric?;
    checked=const { super::standard::quote() };
    numeric=checked.ok_or(size_error);
    let support=numeric?;
    let combined=combine(schema,parent,support);
    combined
}
/// 实际组合接缝；逐子值取最大，最终加法受检，拒绝溢出；O(1)，无申请。
pub(super) fn combine(schema:u64,parent:u64,support:u64)->Result<u64>{
    let size_error=Error::new(ErrorCode::RepresentationCapacityExceeded);
    let mut child=schema;
    let larger=support>child;
    if larger {child=support;}
    let checked=parent.checked_add(child);
    let numeric=checked.ok_or(size_error);
    numeric
}
