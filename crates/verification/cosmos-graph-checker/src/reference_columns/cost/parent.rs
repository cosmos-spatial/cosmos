use super::{frames as h,arithmetic::sum};
pub(super) const fn compute()->Option<u64>{sum(&[(1,h::entry()),(1,h::vertex_step()),(1,h::edge_step()),(1,h::vertex_item()),(1,h::edge_item()),(1,h::query())])}
