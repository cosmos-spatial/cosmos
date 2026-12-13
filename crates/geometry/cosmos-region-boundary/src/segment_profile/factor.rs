use super::{Parameter, Square};
use core::cmp::Ordering;

/// 源参数上的符号证据。重根保留两次出现，排序后占同一秩。
#[derive(Clone, Copy)]
pub enum Factor {
    Constant(Ordering),
    Linear { root: Parameter, rising: bool },
    Convex { n: i128, d: i128, square: Square },
}
