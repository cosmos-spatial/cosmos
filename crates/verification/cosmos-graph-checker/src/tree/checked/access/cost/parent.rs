use super::{frames as f, arithmetic::sum};
/// 全部11H仅在const中消费；非递归父帧各至多一次，保守相加。
pub(super) const fn terms<K>() -> [(u64, Option<u64>); 11] {
    [(1,f::view::<K>()),(1,f::count::<K>()),(1,f::position::<K>()),(1,f::read::<K>()),
     (1,f::to_node_index()),(1,f::index::<K>()),(1,f::clone::<K>()),(1,f::query()),
     (1,f::combine()),(1,f::slice()),(1,f::ptr_eq())]
}
pub(super) const fn compute<K>() -> Option<u64> { sum(&terms::<K>()) }
