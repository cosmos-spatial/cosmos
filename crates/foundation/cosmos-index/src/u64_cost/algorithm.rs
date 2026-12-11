//! 稳定归并、二分和两种扫描的逐帧保留；三层归并分别累计参数。

use core::ops::Range;
use cosmos_foundation::{CancellationToken, Error, Result};
use cosmos_memory::LoanBuffer;
use crate::{SortedIndices, U64KeySource};
use crate::merge_cursor::MergeCursor;
use super::{leaves::Leaves, loan::LoanCosts, source::SourceCosts};

pub(super) struct Algorithms {
    pub sort: u64, pub lower: u64, pub upper: u64, pub equal: u64, pub group: u64, pub prefix: u64,
}

pub(super) const fn compute<K>(leaf: &Leaves, loan: &LoanCosts, source: &SourceCosts) -> Option<Algorithms> {
    let identity = total!(bytes!(&mut LoanBuffer<'_,u64>),bytes!(usize),bytes!(CancellationToken<'_>),
        copies!(3,usize),bytes!(u64),bytes!(Result<u64>),bytes!(Result<()>),
        bytes!(Result<bool>),bytes!(Error),largest!(leaf.observe,loan.len,leaf.to_u64,loan.append));
    let chunk = total!(bytes!(&U64KeySource<'_,K>),bytes!(&[u64]),bytes!(&mut LoanBuffer<'_,u64>),
        bytes!(&mut MergeCursor),bytes!(CancellationToken<'_>),bytes!(usize),copies!(5,u64),
        bytes!(bool),copies!(2,Result<u64>),bytes!(Result<()>),bytes!(Result<bool>),bytes!(Error),
        largest!(leaf.observe,leaf.read,source.key,loan.append));
    let pass = total!(bytes!(&U64KeySource<'_,K>),bytes!(&LoanBuffer<'_,u64>),
        bytes!(&mut LoanBuffer<'_,u64>),bytes!(usize),bytes!(CancellationToken<'_>),
        bytes!(&[u64]),copies!(4,usize),bytes!(MergeCursor),bytes!(bool),bytes!(Result<bool>),
        bytes!(Result<()>),bytes!(Result<()>),bytes!(Error),
        largest!(leaf.observe,loan.slice,loan.truncate,loan.len,chunk));
    let sort = total!(bytes!(&U64KeySource<'_,K>),copies!(2,&mut LoanBuffer<'_,u64>),
        bytes!(CancellationToken<'_>),bytes!(u64),copies!(4,usize),copies!(2,bool),bytes!(&[u64]),
        bytes!(SortedIndices<'_,'_,'_,K>),bytes!(Result<usize>),bytes!(Result<bool>),bytes!(Result<()>),
        bytes!(Result<SortedIndices<'_,'_,'_,K>>),bytes!(Error),
        largest!(leaf.observe,source.len,leaf.to_usize,loan.capacity,loan.truncate,identity,pass,loan.slice));
    let lower = total!(bytes!(&SortedIndices<'_,'_,'_,K>),bytes!(u64),bytes!(CancellationToken<'_>),
        copies!(3,usize),bytes!(u64),copies!(2,Result<u64>),bytes!(Result<u64>),bytes!(Error),
        largest!(leaf.observe,source.key_at_rank,leaf.to_u64));
    // upper仅改变全序分割条件，形参、局部、完整返回及直接调用逐项相同。
    let upper = lower;
    let equal = total!(bytes!(&SortedIndices<'_,'_,'_,K>),bytes!(u64),bytes!(CancellationToken<'_>),
        copies!(2,u64),copies!(2,Result<u64>),bytes!(Range<u64>),bytes!(Result<Range<u64>>),
        bytes!(Error),largest!(leaf.observe,lower,upper));
    let group_step = total!(bytes!(&SortedIndices<'_,'_,'_,K>),bytes!(&mut LoanBuffer<'_,u64>),
        bytes!(&mut usize),bytes!(CancellationToken<'_>),copies!(2,usize),copies!(3,u64),
        copies!(3,Result<u64>),bytes!(Result<()>),bytes!(Result<bool>),bytes!(Error),
        largest!(leaf.observe,source.key_at_rank,leaf.to_u64,loan.append));
    let group = total!(bytes!(&SortedIndices<'_,'_,'_,K>),bytes!(&mut LoanBuffer<'_,u64>),
        bytes!(CancellationToken<'_>),copies!(3,usize),copies!(2,u64),bytes!(bool),bytes!(&[u64]),
        bytes!(Result<usize>),bytes!(Result<u64>),bytes!(Result<bool>),bytes!(Result<()>),
        bytes!(Result<&[u64]>),bytes!(Error),
        largest!(leaf.observe,leaf.to_u64,leaf.count,leaf.to_usize,loan.capacity,
            loan.truncate,loan.append,loan.slice,group_step));
    let prefix = take_cost!(prefix_cost(leaf,loan));
    Some(Algorithms { sort,lower,upper,equal,group,prefix })
}

/// 前缀生产链的单一编译期公式；旧05A和一般关系消费者共用，失败逐层传播。
pub(crate) const fn prefix_cost(leaf: &Leaves, loan: &LoanCosts) -> Option<u64> {
    let prefix_step = total!(bytes!(&[u64]),bytes!(&mut LoanBuffer<'_,u64>),bytes!(CancellationToken<'_>),
        bytes!(&[u64]),copies!(2,usize),copies!(4,u64),copies!(2,Result<u64>),bytes!(Option<u64>),
        bytes!(Result<()>),bytes!(Result<bool>),bytes!(Error),
        largest!(leaf.observe,loan.len,loan.slice,leaf.read,leaf.base_add,loan.append));
    let prefix = total!(bytes!(&[u64]),bytes!(&mut LoanBuffer<'_,u64>),bytes!(CancellationToken<'_>),
        copies!(2,usize),copies!(2,u64),bytes!(bool),bytes!(&[u64]),bytes!(Result<usize>),
        bytes!(Result<u64>),bytes!(Result<bool>),bytes!(Result<()>),bytes!(Result<&[u64]>),bytes!(Error),
        largest!(leaf.observe,leaf.to_u64,leaf.count,leaf.to_usize,loan.capacity,
            loan.truncate,loan.append,loan.slice,prefix_step));
    Some(prefix)
}
