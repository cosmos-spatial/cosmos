use cosmos_graph_schema::{VertexKind,EdgeKind};
use cosmos_index::{permutation_read_support_costs,permutation_to_old_control_cost};
use cosmos_memory::{LoanControlCosts,loan_control_costs};use super::arithmetic::maximum;
/// 完整七字段支持记录先成功，再投影；未用字段未知不能被max吞掉。
pub(super) const fn loan_quote(source:Option<LoanControlCosts>)->Option<u64>{let source=match source{Some(value)=>value,None=>return None};maximum(&[Some(source.len),Some(source.capacity),Some(source.append),Some(source.truncate)])}
pub(super) const fn loans()->Option<u64>{loan_quote(loan_control_costs::<u64>())}
pub(super) const fn mappings()->Option<u64>{
 let v=match permutation_read_support_costs::<VertexKind>(){Some(value)=>value,None=>return None};
 let e=match permutation_read_support_costs::<EdgeKind>(){Some(value)=>value,None=>return None};
 maximum(&[Some(v.check_domains),Some(e.check_domains),permutation_to_old_control_cost::<VertexKind>(),permutation_to_old_control_cost::<EdgeKind>()])
}
