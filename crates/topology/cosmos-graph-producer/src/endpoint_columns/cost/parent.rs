use super::{frames as h,arithmetic::sum};
pub(super) const fn compute()->Option<u64>{sum(&[(1,h::build()),(1,h::step()),(1,h::item()),(1,h::query())])}
