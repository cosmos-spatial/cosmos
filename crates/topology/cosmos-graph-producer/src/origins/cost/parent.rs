use super::{frames,arithmetic::sum};
pub(super) const fn compute()->Option<u64>{let h=frames::frames();sum(&[(1,h[0]),(1,h[1]),(1,h[2]),(1,h[3]),(1,h[4]),(1,h[5]),(1,h[6]),(1,h[7])])}
