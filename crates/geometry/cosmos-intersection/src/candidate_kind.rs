//! 完成结果的互斥基数；不存在第二点单独存活的可交付状态。
use crate::ExactPoint;

pub(crate) enum CandidateKind<'o> {
    Empty,
    One(ExactPoint<'o>),
    Two(ExactPoint<'o>, ExactPoint<'o>),
}
