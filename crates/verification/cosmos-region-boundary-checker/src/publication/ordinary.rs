use super::{PreparedContactCurves, PreparedIsolatedContacts, PreparedRegion, PublishedContactCurves, PublishedIsolatedContacts, PublishedRegion};
use crate::error::observe;
use cosmos_foundation::{CancellationToken, Result};
use cosmos_runtime::PreparedResult;

/// 同一次普通闭集合交签发的二维区域、闭接触曲段和孤立点。
pub type PublishedOrdinaryIntersection = (PublishedRegion, PublishedContactCurves, PublishedIsolatedContacts);

/// 各载荷已独立核验，账目仍负责所有实际存储。
pub(crate) struct PreparedOrdinaryIntersection<'l> {
    pub(crate) area: PreparedRegion<'l>,
    pub(crate) curves: PreparedContactCurves<'l>,
    pub(crate) points: PreparedIsolatedContacts<'l>,
}

impl PreparedOrdinaryIntersection<'_> {
    /// 本次调用已经归还其余暂存。观察最终取消后一次移交全部原始载荷。
    pub(crate) fn finish(self, cancel: CancellationToken<'_>) -> Result<PublishedOrdinaryIntersection> {
        observe(cancel)?;
        let PreparedRegion { words: area, shape } = self.area;
        let PreparedContactCurves { words: curves, count: curve_count } = self.curves;
        let PreparedIsolatedContacts { words: points, count: point_count } = self.points;
        let [area, curves, points] = PreparedResult::finish_three_for_return([area, curves, points])
            .map_err(|(error, _owners)| error)?;
        Ok((
            PublishedRegion::new(area, shape),
            PublishedContactCurves::new(curves, curve_count),
            PublishedIsolatedContacts::new(points, point_count),
        ))
    }
}
