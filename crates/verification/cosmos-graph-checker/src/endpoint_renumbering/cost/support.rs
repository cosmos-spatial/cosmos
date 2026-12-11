use cosmos_graph_schema::{VertexKind, EdgeKind};
use cosmos_index::{PermutationReadSupportCosts, permutation_read_support_costs};
use super::arithmetic::maximum;

pub(super) const fn compute(vertices: Option<PermutationReadSupportCosts>, edges: Option<PermutationReadSupportCosts>) -> Option<u64> {
    let vertices = match vertices { Some(value) => value, None => return None };
    let edges = match edges { Some(value) => value, None => return None };
    maximum(&[Some(vertices.check_domains),Some(vertices.to_new),Some(edges.check_domains),Some(edges.to_new)])
}
pub(super) const fn quote() -> Option<u64> {
    compute(permutation_read_support_costs::<VertexKind>(),permutation_read_support_costs::<EdgeKind>())
}
