//! 已发布目录的同步借读。仅本模块能从真实行创建借用端点，核验绑定实际记录。
use super::{PublishedAlgebraicProjection as Image, scalar, super::{Arena,Scalar}};
use crate::error::rejected;
use core::cmp::Ordering;
use cosmos_foundation::Result;
use cosmos_region_boundary::line_projection::{Intervals, Metric};

#[derive(Clone,Copy)]
pub(super) struct Source<'a>(pub(super) &'a Image);

#[derive(Clone,Copy)]
pub(super) struct End<'a>(&'a [u32]);

pub(super) type Span<'a> = [End<'a>;2];

/// 只读暴露已选两端的原始记录。选行与真实来源的几何关系另行独立检查。
pub(super) fn records<'a>(row: &Span<'a>) -> Result<[&'a [u32];2]> {
    Ok([row[0].0,row[1].0])
}

impl<'a> Intervals<Arena<'_, '_>> for Source<'a> {
    type End = End<'a>;

    fn count(self) -> usize { self.0.interval_count() }

    fn row(self, i: usize) -> Result<Span<'a>> {
        let row = self.0.interval(i).ok_or_else(rejected)?;
        Ok([End(row.start.data),End(row.end.data)])
    }

    fn compare(w: &mut Arena<'_, '_>, a: End<'a>, b: End<'a>) -> Result<Ordering> {
        scalar::compare(w,a.0,b.0)
    }
}

impl<'a,'l,'c> Metric<Arena<'l,'c>> for Source<'a> {
    fn direction(self, w: &mut Arena<'l,'c>) -> Result<[Scalar;2]> {
        let [x,y] = self.0.frame()?.direction;
        Ok([Scalar([w.rational(x.0)?,1]),Scalar([w.rational(y.0)?,1])])
    }

    fn integer(w: &mut Arena<'l,'c>, nm: u64) -> Result<Scalar> {
        Scalar::integer(w,i128::from(nm))
    }

    fn import(w: &mut Arena<'l,'c>, end: End<'a>) -> Result<Scalar> {
        scalar::import(w,end.0)
    }

    fn scoped(w: &mut Arena<'l,'c>, run: impl FnOnce(&mut Arena<'l,'c>) -> Result<()>) -> Result<()> {
        scoped(w,run)
    }
}

/// 只能回到当次调用的入口。帧和限值若有借用，已位于这个回退点以前。
pub(super) fn scoped<'l,'c,T>(
    w: &mut Arena<'l,'c>, run: impl FnOnce(&mut Arena<'l,'c>) -> Result<T>,
) -> Result<T> {
    let base = w.mark();
    let result = run(w);
    w.trim(base);
    result
}
