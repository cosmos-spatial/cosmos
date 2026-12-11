//! 一般关系新增双域绑定与总出现数的单一控制费用；只在const规划。
use cosmos_foundation::{Error, Result};
use crate::{Domain, RelationView};
pub(super) const fn binding<S,T>(error:u64)->Option<u64>{
    let source=take_cost!(crate::permutation_cost::read::ptr_eq::<S>());
    let target=take_cost!(crate::permutation_cost::read::ptr_eq::<T>());
    Some(total!(bytes!(&RelationView<'_,'_,'_,'_,S,T>),bytes!(&Domain<S>),bytes!(&Domain<T>),
        bytes!(bool),bytes!(Result<()>),bytes!(Error),largest!(source,target,error)))
}
pub(super) const fn total<S,T>(slice_len:u64,to_u64:u64)->Option<u64>{
    Some(total!(bytes!(&RelationView<'_,'_,'_,'_,S,T>),bytes!(&[u64]),bytes!(usize),bytes!(Result<u64>),largest!(slice_len,to_u64)))
}
