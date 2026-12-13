//! 同一圆行程上所有已验单对最小值的比较。零距不需要任何代表射线。

use super::{directions::{Frame, Sample, dot}, entry, scratch::Scratch, super::{ClearanceSupport,sources::Rank}};
use crate::error::rejected;
use core::cmp::Ordering::{self, Equal, Greater, Less};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_region_boundary::{arc_profile::{CircularSource, Query}, foot_coordinate};
use cosmos_runtime::ResourceLedger;

pub(super) struct Ranking<'a,'l,'c> {
    path: CircularSource,
    frame: Frame,
    targets: &'a [ClearanceSupport],
    scratch: Scratch<'l,'c>,
    cancel: CancellationToken<'c>,
}

impl<'a,'l,'c> Rank<'a,'l,'c> for Ranking<'a,'l,'c> {
    type Source = CircularSource;
    type Value = Option<(Sample,ClearanceSupport)>;

    fn new(
        path: CircularSource, targets: &'a [ClearanceSupport], ledger: &'l ResourceLedger,
        cancel: CancellationToken<'c>,
    ) -> Result<Self> {
        let frame = Frame::new(path)?;
        Ok(Self { path,frame,targets,scratch:Scratch::new(ledger,cancel),cancel })
    }

    fn minimum(&mut self, index: usize) -> Result<Self::Value> {
        let target = *self.targets.get(index).ok_or_else(rejected)?;
        let query = Query::on_path(self.path,target,0)?;
        let (_,minimum) = entry::solve(query,&mut self.scratch,self.cancel)?;
        Ok(minimum.map(|sample| (sample,target)))
    }

    fn compare(&mut self, x: Self::Value, y: Self::Value) -> Result<Ordering> {
        match (x,y) {
            (None,None) => Ok(Equal),
            (None,Some(_)) => Ok(Less),
            (Some(_),None) => Ok(Greater),
            (Some((a,s)),Some((b,t))) => {
                let r = dot(self.frame.start,self.frame.start);
                foot_coordinate::compare_directions(
                    self.frame.center,r,[a.ray,b.ray],[(s,a.kind),(t,b.kind)],
                    self.scratch.distances()?,self.cancel,
                )
            }
        }
    }
}
