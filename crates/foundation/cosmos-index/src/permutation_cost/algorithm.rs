//! 双域检查、适配与查询的具名H+max；只在泛型inline const中执行。

use cosmos_foundation::{CancellationToken, Error, Result};
use cosmos_memory::{Bitmap, Dirty, LoanBuffer, MarkOutcome, Ready};
use crate::{Domain, PermutationView, SortedIndices, U64KeySource};
use crate::u64_cost::{leaves::Leaves, loan::LoanCosts, source::SourceCosts};
use super::bitmap::BitmapCosts;

pub(super) struct AlgorithmCosts {
    #[cfg(test)]
    pub write: u64,
    #[cfg(test)]
    pub step: u64,
    pub check: u64, pub adapt: u64,
    pub len: u64, pub to_old: u64, pub to_new: u64,
}

pub(super) const fn compute<K>(leaf: &Leaves, loan: &LoanCosts, source: &SourceCosts, bitmap: &BitmapCosts) -> Option<AlgorithmCosts> {
    let get_mut = total!(bytes!(&mut [u64]),bytes!(usize),bytes!(Option<&mut u64>));
    let write = total!(bytes!(&mut [u64]),bytes!(usize),bytes!(u64),bytes!(Option<&mut u64>),
        bytes!(&mut u64),bytes!(Result<()>),bytes!(Error),largest!(get_mut,leaf.error));
    let step = total!(bytes!(&[u64]),bytes!(u64),bytes!(&mut LoanBuffer<'_,u64>),
        bytes!(&mut Bitmap<'_,Ready>),bytes!(&mut usize),bytes!(CancellationToken<'_>),
        copies!(4,usize),copies!(2,u64),bytes!(Result<u64>),bytes!(Result<usize>),
        bytes!(Result<u64>),bytes!(Result<MarkOutcome>),bytes!(MarkOutcome),bytes!(&mut [u64]),
        bytes!(Result<()>),bytes!(Result<bool>),bytes!(Error),
        largest!(leaf.observe,leaf.read,leaf.to_usize,leaf.to_u64,bitmap.mark,loan.mut_slice,write,leaf.error));
    let check = total!(copies!(2,&Domain<K>),bytes!(&[u64]),bytes!(&mut LoanBuffer<'_,u64>),
        bytes!(LoanBuffer<'_,u8>),bytes!(CancellationToken<'_>),copies!(2,u64),copies!(4,usize),
        bytes!(Result<usize>),bytes!(Result<()>),
        bytes!(core::result::Result<Bitmap<'_,Dirty>,(Error,LoanBuffer<'_,u8>)>),
        bytes!(core::result::Result<Bitmap<'_,Ready>,(Error,Bitmap<'_,Dirty>)>),
        bytes!(Bitmap<'_,Dirty>),bytes!(Bitmap<'_,Ready>),bytes!(LoanBuffer<'_,u8>),
        bytes!(Bitmap<'_,Dirty>),bytes!(Error),bytes!(Result<bool>),bytes!(bool),bytes!(&[u64]),
        bytes!(PermutationView<'_,'_,'_,'_,K>),bytes!(Result<PermutationView<'_,'_,'_,'_,K>>),bytes!(Error),
        largest!(leaf.observe,source.domain_len,leaf.to_usize,loan.capacity,bitmap.prepare,bitmap.reset,
            loan.truncate,loan.fill,loan.slice,step,leaf.error));
    let source_domain = total!(bytes!(&U64KeySource<'_,K>),bytes!(&Domain<K>));
    let adapt = total!(bytes!(&SortedIndices<'_,'_,'_,K>),bytes!(&Domain<K>),
        bytes!(&mut LoanBuffer<'_,u64>),bytes!(LoanBuffer<'_,u8>),bytes!(CancellationToken<'_>),
        bytes!(&Domain<K>),bytes!(&U64KeySource<'_,K>),bytes!(&[u64]),
        bytes!(Result<PermutationView<'_,'_,'_,'_,K>>),bytes!(Error),largest!(source_domain,check));
    let len = total!(bytes!(&PermutationView<'_,'_,'_,'_,K>),bytes!(u64),source.domain_len);
    let to_old = take_cost!(super::read::to_old::<K>(leaf,source.domain_resolve,source.domain_position));
    // 两方向实际签名、槽类型和子链完全一致，分别形成两个具名结果。
    let to_new = take_cost!(super::read::to_new::<K>(leaf,source.domain_resolve,source.domain_position));
    Some(AlgorithmCosts { #[cfg(test)] write,#[cfg(test)] step,check,adapt,len,to_old,to_new })
}
