//! 阶段宿主报价登记与无owner账前守卫。
mod frames;
mod query;
mod reference;
pub(super) use query::stage_control_query;
use super::super::cost::arithmetic::sum;
const fn added<K>()->Option<u64>{sum(&[(1,frames::all::<K>()),(1,super::super::observation::cost::request())])}
pub(super) const fn require_stage_cover<K>()->u64{
 match sum(&[(1,Some(super::super::cost::test::require_test_cover::<K>())),(1,added::<K>())]){Some(value)=>value,None=>panic!("SOURCE_TREE_STAGE_STATIC_UNSUPPORTED")}
}
