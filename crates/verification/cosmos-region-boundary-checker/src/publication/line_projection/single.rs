//! 一次只借入一个普通分项。保留原生类型，避免建立临时集合或虚构其他维度。
use super::{
    LineProjectionCost, LineProjectionFrame, PublishedLineProjection, curve_source::Curves,
    parts, point_source::Points,
};
use crate::{PublishedContactCurves, PublishedIsolatedContacts};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_pointset_checker::{Point, PointSet};
use cosmos_support_checker::PublishedSupportContacts;

/// 供普通分项的 SDK 与桥接入口共享。整份报告由相应的多分项入口统一读取。
pub enum ProjectionPart<'a> {
    Point(Point),
    PointSet(&'a PointSet),
    ContactCurves(&'a PublishedContactCurves),
    IsolatedPoints(&'a PublishedIsolatedContacts),
    WireIsolatedPoints(&'a PublishedSupportContacts),
}

impl ProjectionPart<'_> {
    /// 仅向下传递尚未计入的外层控制，输入借用与取消状态由本次投影核算。
    pub fn project(
        self, frame: LineProjectionFrame<'_>, cancel: CancellationToken<'_>, outer: u64,
    ) -> Result<(PublishedLineProjection, LineProjectionCost)> {
        let (curves, points) = match self {
            Self::Point(p) => (Curves::Empty, Points::Single(p)),
            Self::PointSet(p) => (Curves::Empty, Points::Integers(p)),
            Self::ContactCurves(c) => (Curves::Contacts(c), Points::Empty),
            Self::IsolatedPoints(p) => (Curves::Empty, Points::Contacts(p)),
            Self::WireIsolatedPoints(p) => (Curves::Empty, Points::Wire(p)),
        };
        parts::project(None, curves, points, frame, cancel, outer)
    }
}
