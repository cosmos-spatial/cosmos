//! 只向同帧间距候选生成提供两个只读目录、精确算术和取消状态。
use super::super::{PublishedAlgebraicProjection as Image, rows::{Source,Span}, super::Arena};
use core::cmp::Ordering;
use cosmos_foundation::Result;
use cosmos_region_boundary::line_projection;

pub(super) fn closest<'a>(w: &mut Arena<'_,'_>, inputs: [&'a Image;2]) -> Result<Option<Span<'a>>> {
    let cancel = w.cancel;
    line_projection::closest(w,inputs.map(Source),cancel)
}

pub(super) fn threshold(
    w: &mut Arena<'_,'_>, inputs: [&Image;2], limit_nm: u64,
) -> Result<Option<Ordering>> {
    let cancel = w.cancel;
    line_projection::threshold(w,inputs.map(Source),limit_nm,cancel)
}
