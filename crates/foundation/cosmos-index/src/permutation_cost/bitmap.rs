//! 既有Bitmap完整调用链的编译期映射，u8 Loan按实际类型独立实例化。

use cosmos_foundation::{CancellationToken, Error, Result};
use cosmos_memory::{Bitmap, Dirty, LoanBuffer, MarkOutcome, Ready};
use crate::u64_cost::{leaves::Leaves, loan::LoanCosts};

pub(crate) struct BitmapCosts {
    pub bytes: u64, pub prepare: u64,
    #[cfg(test)]
    pub reset_step: u64,
    pub reset: u64, pub mark: u64,
}

pub(crate) const fn compute(leaf: &Leaves, loan: &LoanCosts) -> Option<BitmapCosts> {
    let capacity_error = total!(bytes!(Error),leaf.error);
    // ok_or_else的具名函数项是ZST：无运行期环境槽，不能替换为fn指针。
    let ok_or = total!(bytes!(Option<usize>),bytes!(Result<usize>),bytes!(Error),capacity_error);
    let bool_u64 = total!(bytes!(bool),bytes!(u64));
    let bytes = total!(bytes!(u64),copies!(4,u64),bytes!(bool),bytes!(Option<usize>),
        bytes!(Result<usize>),bytes!(Error),largest!(bool_u64,leaf.base_to_usize,ok_or));
    let prepare = total!(bytes!(LoanBuffer<'_,u8>),bytes!(u64),bytes!(Result<usize>),
        copies!(2,usize),bytes!(bool),bytes!(Bitmap<'_,Dirty>),bytes!(Error),
        bytes!(core::result::Result<Bitmap<'_,Dirty>,(Error,LoanBuffer<'_,u8>)>),bytes!(Error),
        largest!(bytes,loan.capacity,capacity_error));
    let reset_step = total!(bytes!(&mut Bitmap<'_,Dirty>),bytes!(&mut usize),bytes!(CancellationToken<'_>),
        copies!(5,usize),copies!(3,bool),bytes!(Result<usize>),bytes!(&mut [u8]),bytes!(&mut u8),
        bytes!(Result<()>),bytes!(Result<()>),bytes!(Error),
        largest!(leaf.token,bytes,loan.len,loan.mut_slice,loan.append,leaf.error));
    let reset = total!(bytes!(Bitmap<'_,Dirty>),bytes!(CancellationToken<'_>),bytes!(Bitmap<'_,Dirty>),
        copies!(2,usize),copies!(2,Result<()>),bytes!(Result<usize>),bytes!(bool),
        bytes!(Bitmap<'_,Ready>),bytes!(Error),bytes!(Bitmap<'_,Dirty>),
        bytes!(core::result::Result<Bitmap<'_,Ready>,(Error,Bitmap<'_,Dirty>)>),bytes!(Error),
        largest!(reset_step,bytes,loan.truncate));
    let mark = total!(bytes!(&mut Bitmap<'_,Ready>),bytes!(u64),bytes!(bool),bytes!(usize),bytes!(u64),
        bytes!(Option<usize>),bytes!(Result<usize>),copies!(3,u8),bytes!(&[u8]),bytes!(&mut [u8]),
        bytes!(&u8),bytes!(&mut u8),bytes!(bool),bytes!(MarkOutcome),bytes!(Result<MarkOutcome>),bytes!(Error),
        largest!(leaf.base_to_usize,ok_or,loan.slice,loan.mut_slice,capacity_error));
    Some(BitmapCosts { bytes,prepare,#[cfg(test)] reset_step,reset,mark })
}
