//! 唯一一般精确边界载荷，含共享数值记录及稳定游走后继。

mod anchors;
mod freeze;
mod verify;
#[cfg(test)]
mod tests;

use super::{
    numbers::{Numbers,ValueRef}, view::{AlgebraicArcView,AlgebraicBoundaryPieceView,AlgebraicScalarView,AlgebraicSegmentView},
};
use crate::error::{capacity_error,rejected,require};
use cosmos_foundation::Result;
use cosmos_intersection::ArcDirection;
pub(super) use freeze::prepare;

const STRIDE: usize = 12;

#[derive(Clone,Copy)]
pub(in crate::algebraic) struct Packed<'a> {
    records: &'a [u32],
    numbers: &'a [u32],
    pub(in crate::algebraic) walks: usize,
}

#[derive(Clone,Copy)]
pub(super) struct ExactEdge<'a> {
    pub(super) walk: usize,
    pub(super) successor: usize,
    pub(super) arc: Option<ArcDirection>,
    pub(super) calculations:u32,
    pub(super) carry: [ValueRef<'a>;4],
    pub(super) ends: [[ValueRef<'a>;2];2],
}

impl<'a> Packed<'a> {
    pub(in crate::algebraic) fn read(words: &'a [u32]) -> Result<Self> {
        let [count,walks,words @ ..] = words else { return Err(rejected()); };
        let slots = (*count as usize).checked_mul(STRIDE).ok_or_else(capacity_error)?;
        let (records,numbers) = words.split_at_checked(slots).ok_or_else(rejected)?;
        Ok(Self { records,numbers,walks:*walks as usize })
    }

    pub(in crate::algebraic) fn len(self) -> usize { self.records.len()/STRIDE }

    pub(in crate::algebraic) fn topology(self,index:usize) -> Result<(usize,usize)> {
        let edge = self.edge(index)?;
        Ok((edge.walk,edge.successor))
    }

    pub(in crate::algebraic) fn piece(self,index:usize) -> Result<AlgebraicBoundaryPieceView<'a>> {
        let edge = self.edge(index)?;
        let endpoints = edge.ends.map(|p| p.map(AlgebraicScalarView));
        let [a,b,c,d] = edge.carry.map(AlgebraicScalarView);
        Ok(match edge.arc {
            None => AlgebraicBoundaryPieceView::Segment(AlgebraicSegmentView { normal:[a,b],offset:c,endpoints }),
            Some(direction) => AlgebraicBoundaryPieceView::Arc(AlgebraicArcView {
                center:[a,b],radius_squared:c,radius:d,endpoints,direction,
            }),
        })
    }

    pub(super) fn edge(self,index:usize) -> Result<ExactEdge<'a>> {
        require(index<self.len())?;
        let record = &self.records[index*STRIDE..(index+1)*STRIDE];
        let &[walk,successor,arc,a,b,c,d,x,y,u,v,calculations] = record else { return Err(rejected()); };
        let read = |i| Numbers::from_words(self.numbers,i as usize);
        let arc = match arc {
            0=>None, 1=>Some(ArcDirection::Counterclockwise), 2=>Some(ArcDirection::Clockwise),
            _=>return Err(rejected()),
        };
        let carry = [read(a)?,read(b)?,read(c)?,read(d)?];
        let ends = [[read(x)?,read(y)?],[read(u)?,read(v)?]];
        Ok(ExactEdge { walk:walk as usize,successor:successor as usize,arc,carry,ends,calculations })
    }
}
