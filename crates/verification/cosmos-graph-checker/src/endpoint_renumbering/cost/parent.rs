use super::{frames, arithmetic::sum};
/// 非递归五父保守全和，仅const执行；任一非主导未知也拒绝。
pub(super) const fn compute() -> Option<u64> {
    sum(&[(1,frames::entry()),(1,frames::step()),(1,frames::edge()),(1,frames::compare()),(1,frames::query())])
}
