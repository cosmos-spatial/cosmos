//! 规划实际调用的叶链；不复制 Memory/Runtime 的私有类型或费用公式。

use cosmos_foundation::{Error, Result};
use crate::u64_cost::leaves::Leaves;

pub(super) struct PlanningCosts {
    pub slice_len: u64, pub size_of_u64: u64, pub base_add: u64, pub base_mul: u64,
    pub base_sub: u64, pub ok_or: u64, pub query: u64,
}

pub(super) const fn compute(leaf: &Leaves) -> Option<PlanningCosts> {
    let slice_len = total!(bytes!(&[u64]),bytes!(usize));
    let size_of_u64 = bytes!(usize);
    // 三条实际 base 算术链均为 (u64,u64)->Option<u64>，且没有局部。
    let base_add = leaf.base_add;
    let base_mul = leaf.base_add;
    let base_sub = leaf.base_add;
    let ok_or = total!(bytes!(Option<u64>),bytes!(Error),bytes!(u64),bytes!(Result<u64>),bytes!(Error));
    let query = total!(bytes!(Option<u64>),bytes!(u64),bytes!(Result<u64>),bytes!(Error),leaf.error);
    Some(PlanningCosts { slice_len,size_of_u64,base_add,base_mul,base_sub,ok_or,query })
}
