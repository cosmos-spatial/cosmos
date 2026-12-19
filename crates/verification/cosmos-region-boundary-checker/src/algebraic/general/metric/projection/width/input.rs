//! 只读来源。参数帧与端点均随同一个已发布目录借用。
use super::super::PublishedAlgebraicProjection;
use crate::PublishedLineProjection;

#[derive(Clone,Copy)]
pub(super) enum Input<'a> {
    Ordinary(&'a PublishedLineProjection),
    Algebraic(&'a PublishedAlgebraicProjection),
}
