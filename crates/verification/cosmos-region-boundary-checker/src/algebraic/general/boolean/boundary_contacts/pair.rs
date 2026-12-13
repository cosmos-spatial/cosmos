use super::{Input, PublishedSupport};

/// 第一份总是区域真边界。线集只占第二组，不能改变第一组的精确弧向。
#[derive(Clone, Copy)]
pub(super) enum Pair<'a> {
    Regions([Input<'a>; 2]),
    Wire(Input<'a>, &'a PublishedSupport),
}
