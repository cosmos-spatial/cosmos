use cosmos_graph_schema::{VertexKind,EdgeKind};
use cosmos_index::{permutation_read_support_costs,permutation_to_old_control_cost};
use cosmos_memory::{LoanControlCosts,loan_control_costs};
use super::arithmetic::maximum;
/// 两完整七字段Loan来源先成功才投影；未用字段失败不得取得部分记录。
pub(super) const fn loan_quote(wide:Option<LoanControlCosts>,narrow:Option<LoanControlCosts>)->Option<u64>{
    let wide=match wide{Some(value)=>value,None=>return None};
    let narrow=match narrow{Some(value)=>value,None=>return None};
    maximum(&[Some(wide.len),Some(wide.capacity),Some(wide.truncate),Some(wide.append),
        Some(narrow.len),Some(narrow.capacity),Some(narrow.truncate),Some(narrow.append)])
}
pub(super) const fn mappings()->Option<u64>{
    let vertices=match permutation_read_support_costs::<VertexKind>(){Some(value)=>value,None=>return None};
    let edges=match permutation_read_support_costs::<EdgeKind>(){Some(value)=>value,None=>return None};
    maximum(&[Some(vertices.check_domains),Some(edges.check_domains),permutation_to_old_control_cost::<VertexKind>(),permutation_to_old_control_cost::<EdgeKind>()])
}
pub(super) const fn loans()->Option<u64>{loan_quote(loan_control_costs::<u64>(),loan_control_costs::<u8>())}