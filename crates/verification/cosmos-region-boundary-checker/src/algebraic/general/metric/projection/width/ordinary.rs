//! 普通目录只借用正在比较的二次端点。生成路径逐端转写，不先转换整份投影。
use super::super::{lift, rows, super::{Arena,Scalar}};
use crate::{PublishedLineProjection, RegionCoordinate, error::rejected};
use core::cmp::Ordering;
use cosmos_foundation::Result;
use cosmos_region_boundary::line_projection::{Intervals, Metric};

#[derive(Clone,Copy)]
pub(super) struct Ordinary<'a>(pub(super) &'a PublishedLineProjection);

impl<'a> Intervals<Arena<'_, '_>> for Ordinary<'a> {
    type End = RegionCoordinate<'a>;

    fn count(self) -> usize { self.0.interval_count() }

    fn row(self, index: usize) -> Result<[Self::End;2]> {
        let row = self.0.interval(index).ok_or_else(rejected)?;
        Ok([row.start,row.end])
    }

    fn compare(w: &mut Arena<'_, '_>, a: Self::End, b: Self::End) -> Result<Ordering> {
        rows::scoped(w,|ctx| {
            let (x,y) = (lift::endpoint(ctx,a)?,lift::endpoint(ctx,b)?);
            x.compare(ctx,y)
        })
    }
}

impl<'l,'c> Metric<Arena<'l,'c>> for Ordinary<'_> {
    fn direction(self, w: &mut Arena<'l,'c>) -> Result<[Scalar;2]> {
        let [x,y] = self.0.frame()?.direction;
        Ok([Scalar([w.rational(x.into())?,1]),Scalar([w.rational(y.into())?,1])])
    }

    fn integer(w: &mut Arena<'l,'c>, nm: u64) -> Result<Scalar> {
        Scalar::integer(w,i128::from(nm))
    }

    fn import(w: &mut Arena<'l,'c>, end: Self::End) -> Result<Scalar> {
        lift::endpoint(w,end)
    }

    fn scoped(w: &mut Arena<'l,'c>, run: impl FnOnce(&mut Arena<'l,'c>) -> Result<()>) -> Result<()> {
        rows::scoped(w,run)
    }
}
