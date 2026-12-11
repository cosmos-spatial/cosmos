use super::{frames as h, arithmetic::sum};
/// 全部十父相加，无运行期表；完整非递归路径每父最多同时保留一份。
pub(super) const fn terms<K>() -> [(u64,Option<u64>);10] {
    [(1,h::build::<K>()),(1,h::plan()),(1,h::produce::<K>()),(1,h::check::<K>()),
     (1,h::observe()),(1,h::to_u64()),(1,h::add64()),(1,h::query()),(1,h::combine()),(1,h::drop_building())]
}
pub(super) const fn compute<K>() -> Option<u64> { sum(&terms::<K>()) }
