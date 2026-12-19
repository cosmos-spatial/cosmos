//! 按普通投影已发布的二次端点逐行转写。每个端点只打包自己的可达节点。
use super::super::{candidate::Packed,super::{Arena,Scalar}};
use crate::{PublishedLineProjection,RegionCoordinate,error::{observe,rejected}};
use cosmos_foundation::Result;
use cosmos_region_boundary::line_projection;

/// 直接传入原支号，不在适配层选择根或改写表达式。
pub(in super::super) fn endpoint(w: &mut Arena<'_, '_>, value: RegionCoordinate<'_>) -> Result<Scalar> {
    let center = Scalar([w.rational(value.center().into())?,1]);
    let radical = match value.radical() {
        Some((branch,b)) => Some((branch,Scalar([w.rational(b.into())?,1]))),
        None => None,
    };
    line_projection::lift(w,center,radical)
}

/// 原行已按参数真值规范化。保持原顺序，无需重排。每行压缩完即可复用临时算术区。
pub(super) fn collect<'l>(w: &mut Arena<'l,'_>, source: &PublishedLineProjection) -> Result<Packed<'l>> {
    let n = source.interval_count();
    let mut rows = Packed::new(w,n)?;
    let mark = w.mark();
    for i in 0..n {
        observe(w.cancel)?;
        let row = source.interval(i).ok_or_else(rejected)?;
        let pair = [endpoint(w,row.start)?,endpoint(w,row.end)?];
        rows.push(w,pair)?;
        w.trim(mark);
    }
    Ok(rows)
}
