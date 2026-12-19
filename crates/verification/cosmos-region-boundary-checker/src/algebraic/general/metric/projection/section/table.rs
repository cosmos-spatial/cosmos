//! 按源序追加每个参数根，记录范围和字池只在本次调用内有效。
use super::super::{candidate::{Endpoint, Span}, super::{Arena, Scalar}};
use crate::algebraic::general::buffer::Buffer;
use cosmos_foundation::Result;
use cosmos_region_boundary::line_section::{self,Mark};

pub(super) type Root = line_section::Root<Endpoint>;

pub(super) struct Table<'l> {
    pool: Buffer<'l,u32>,
    pub(super) roots: Buffer<'l,Root>,
}

impl<'l> Table<'l> {
    pub(super) fn new(w: &Arena<'l,'_>) -> Result<Self> {
        Ok(Self {pool:Buffer::new(w.ledger,64)?,roots:Buffer::new(w.ledger,0)?})
    }

    /// 局部表达式按既有压缩合同核过可达性。活动算术区回退不影响已存参数。
    pub(super) fn add(&mut self, w: &Arena<'_, '_>, t: Scalar, mark: Mark) -> Result<()> {
        let value = Endpoint::save(w,t,&mut self.pool)?;
        self.roots.push(Root {value,mark},w.cancel)?;
        Ok(())
    }

    pub(super) fn words(&self) -> &[u32] { self.pool.as_slice() }

    pub(super) fn records(&self, &[a,b]: &Span) -> Result<[&[u32];2]> {
        Ok([a.words(self.words())?,b.words(self.words())?])
    }
}
