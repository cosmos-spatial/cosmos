use cosmos_graph_schema::{VertexKind,EdgeKind};
use cosmos_index::{permutation_read_support_costs,permutation_to_old_control_cost};
use cosmos_memory::{LoanControlCosts,loan_control_costs};
use super::arithmetic::maximum;
/// 先取得两完整七字段记录，再投影len/capacity/truncate/append；未知不裁剪。
pub(super) const fn loan_quote(wide:Option<LoanControlCosts>,narrow:Option<LoanControlCosts>)->Option<u64>{
 let wide=match wide{Some(value)=>value,None=>return None};let narrow=match narrow{Some(value)=>value,None=>return None};
 maximum(&[Some(wide.len),Some(wide.capacity),Some(wide.truncate),Some(wide.append),Some(narrow.len),Some(narrow.capacity),Some(narrow.truncate),Some(narrow.append)])
}
/// 两种实际map方向均计，先取得完整读取支持再投影，to_old不冒to_new来源。
pub(super) const fn mappings()->Option<u64>{
 let v=match permutation_read_support_costs::<VertexKind>(){Some(value)=>value,None=>return None};let e=match permutation_read_support_costs::<EdgeKind>(){Some(value)=>value,None=>return None};
 maximum(&[Some(v.check_domains),Some(v.to_new),permutation_to_old_control_cost::<VertexKind>(),Some(e.check_domains),Some(e.to_new),permutation_to_old_control_cost::<EdgeKind>()])
}
pub(super) const fn loans()->Option<u64>{loan_quote(loan_control_costs::<u64>(),loan_control_costs::<u8>())}
