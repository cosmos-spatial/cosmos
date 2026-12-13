use crate::{PublishedRegion,algebraic::PublishedAlgebraicRegion,error::capacity_error};
use cosmos_foundation::Result;
use core::mem::size_of;

/// 双侧均为已发布的二维正则材料。左右位置影响有序差。
pub enum AlgebraicOperands<'a> {
    Both(&'a PublishedAlgebraicRegion,&'a PublishedAlgebraicRegion),
    LegacyLeft(&'a PublishedRegion,&'a PublishedAlgebraicRegion),
    LegacyRight(&'a PublishedAlgebraicRegion,&'a PublishedRegion),
}

/// 只读的已发布区域输入，按材料的实际表示借用。
#[derive(Clone,Copy)]
pub enum Input<'a> {
    Legacy(&'a PublishedRegion),
    Algebraic(&'a PublishedAlgebraicRegion),
}

impl<'a> AlgebraicOperands<'a> {
    pub(super) fn inputs(self)->[Input<'a>;2] {
        use Input::{Algebraic,Legacy};
        match self {
            Self::Both(a,b)=>[Algebraic(a),Algebraic(b)],
            Self::LegacyLeft(a,b)=>[Legacy(a),Algebraic(b)],
            Self::LegacyRight(a,b)=>[Algebraic(a),Legacy(b)],
        }
    }
}

impl<'a> Input<'a> {
    pub(super) fn len(self)->usize {
        match self {Self::Legacy(a)=>a.edge_count(),Self::Algebraic(a)=>a.piece_count()}
    }

    pub(super) fn borrowed_bytes(self)->Result<u64> {
        match self {
            Self::Legacy(input)=>input.borrowed_bytes(),
            Self::Algebraic(input)=>input.borrowed_bytes(),
        }
    }

    pub(super) fn borrowed([a,b]:[Self;2])->Result<u64> {
        let first=a.borrowed_bytes()?;
        if let (Self::Algebraic(a),Self::Algebraic(b))=(a,b)
            && core::ptr::eq(a,b) {return Ok(first);}
        if let (Self::Legacy(a),Self::Legacy(b))=(a,b)
            && core::ptr::eq(a,b) {return Ok(first);}
        let total=first.checked_add(b.borrowed_bytes()?).ok_or_else(capacity_error)?;
        if let [Some(left),Some(right)]=[a,b].map(Self::ordinary_owner)
            && left.shares_geometry(right) {
            // 同一原料可以同时是一个操作数和另一侧的外扩依据，也可被两侧共同持有。
            let allocation=left.borrowed_bytes()?.checked_sub(size_of::<PublishedRegion>() as u64)
                .ok_or_else(capacity_error)?;
            return total.checked_sub(allocation).ok_or_else(capacity_error);
        }
        Ok(total)
    }

    fn ordinary_owner(self) -> Option<&'a PublishedRegion> {
        match self {
            Self::Legacy(input) => Some(input),
            Self::Algebraic(input) => input.general_offset_seed(),
        }
    }
}
