//! Domain四条具名链的单一成本来源，不改变域或位置的生产行为。

use cosmos_foundation::{Error, Result};
use crate::{Domain, Position};
use super::leaves::Leaves;

pub(crate) struct DomainCosts {
    pub new: u64, pub len: u64, pub position: u64, pub resolve: u64,
}

/// 按实际K的完整Domain/Position类型，受检组成四条H+max链。
/// 仅用于const规划；任一尺寸或加乘不可表示均返回None。O(1)，无分配、
/// 借用逃逸或共享状态；K不提供回调，其值及生命周期均不进入记录。
pub(crate) const fn compute<K>(leaf: &Leaves) -> Option<DomainCosts> {
    let new = total!(bytes!(u64),bytes!(Domain<K>));
    let len = total!(bytes!(&Domain<K>),bytes!(u64));
    let position_new = total!(bytes!(&Domain<K>),bytes!(u64),bytes!(Position<'_,K>));
    let position = total!(bytes!(&Domain<K>),bytes!(u64),bytes!(bool),
        bytes!(Result<Position<'_,K>>),bytes!(Error),largest!(position_new,leaf.error));
    let position_source = total!(bytes!(Position<'_,K>),bytes!(&Domain<K>));
    let position_index = total!(bytes!(Position<'_,K>),bytes!(u64));
    let ptr_eq = total!(copies!(2,*const Domain<K>),bytes!(bool));
    let resolve = total!(bytes!(&Domain<K>),bytes!(Position<'_,K>),bytes!(&Domain<K>),
        bytes!(u64),copies!(2,bool),bytes!(Result<u64>),bytes!(Error),
        largest!(position_source,position_index,ptr_eq,leaf.error));
    Some(DomainCosts { new,len,position,resolve })
}
