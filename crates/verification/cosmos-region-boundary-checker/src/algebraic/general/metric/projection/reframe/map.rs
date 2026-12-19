//! 仅向同线变换提供精确输入，并按输出次序压缩生成库返回的活动参数。
use super::super::{
    PublishedAlgebraicProjection as Image, candidate::Packed, scalar::import, super::{Arena,Scalar},
};
use crate::error::{observe,rejected};
use cosmos_foundation::Result;
use cosmos_intersection::RationalInputLimbs;
use cosmos_region_boundary::line_projection;

pub(super) type Change = line_projection::Change<Scalar>;

pub(super) fn rational(w: &mut Arena<'_, '_>, q: RationalInputLimbs<'_>) -> Result<Scalar> {
    w.rational(q).map(|id| Scalar([id,1]))
}

/// 变换系数属于当前算术区。逐行从同一前缀开始，保存两端后才回退。
pub(super) fn collect<'l>(
    w: &mut Arena<'l,'_>, source: &Image, change: Change,
) -> Result<Packed<'l>> {
    let n = source.interval_count();
    let mut rows = Packed::new(w,n)?;
    let base = w.mark();
    for i in 0..n {
        observe(w.cancel)?;
        let next = change.row(w,n,i,|index| {
            let row = source.interval(index).ok_or_else(rejected)?;
            Ok([row.start.data,row.end.data])
        },import)?;
        rows.push(w,next)?;
        w.trim(base);
    }
    Ok(rows)
}
