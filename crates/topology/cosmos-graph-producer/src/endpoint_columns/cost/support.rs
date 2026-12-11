use cosmos_graph_schema::{VertexKind,EdgeKind};
use cosmos_index::{PermutationReadSupportCosts,permutation_read_support_costs,permutation_to_old_control_cost};
use cosmos_memory::{LoanControlCosts,loan_control_costs};
use super::arithmetic::maximum;
/// 两完整 read 记录与 E.to_old 全部成功后才取所需字段；V.to_old 无消费者。
pub(super) const fn mapping_quote(v:Option<PermutationReadSupportCosts>,e:Option<PermutationReadSupportCosts>,old:Option<u64>)->Option<u64>{
 let v=match v{Some(value)=>value,None=>return None};let e=match e{Some(value)=>value,None=>return None};
 maximum(&[Some(v.check_domains),Some(v.to_new),Some(e.check_domains),old])
}
pub(super) const fn mappings()->Option<u64>{mapping_quote(permutation_read_support_costs::<VertexKind>(),permutation_read_support_costs::<EdgeKind>(),permutation_to_old_control_cost::<EdgeKind>())}
/// 七字段 Loan 来源整体成功后才投影四个实际字段，未知不能被较大链遮盖。
pub(super) const fn loan_quote(loan:Option<LoanControlCosts>)->Option<u64>{
 let loan=match loan{Some(value)=>value,None=>return None};
 maximum(&[Some(loan.len),Some(loan.capacity),Some(loan.truncate),Some(loan.append)])
}
pub(super) const fn loans()->Option<u64>{loan_quote(loan_control_costs::<u64>())}
