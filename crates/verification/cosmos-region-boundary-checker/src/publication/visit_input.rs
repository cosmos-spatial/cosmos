//! 连续部分和行程量测共用同一份经过来源。只借用已核目录，不重建原线集。
use crate::{
    PublishedWireSourceOrder, PublishedWireVisitReport, WireLengthScope as Scope, WireSourceVisit,
    error::{capacity_error, rejected, require},
};
use core::{mem::size_of_val, ops::Range};
use cosmos_foundation::Result;
use cosmos_intersection::ContourClosure;

#[derive(Clone, Copy)]
pub(super) enum VisitInput<'a> {
    Order(&'a PublishedWireSourceOrder<'a>),
    Report(&'a PublishedWireVisitReport),
}

impl<'a> From<&'a PublishedWireSourceOrder<'a>> for VisitInput<'a> {
    fn from(order: &'a PublishedWireSourceOrder<'a>) -> Self { Self::Order(order) }
}

impl<'a> From<&'a PublishedWireVisitReport> for VisitInput<'a> {
    fn from(report: &'a PublishedWireVisitReport) -> Self { Self::Report(report) }
}

impl<'a> VisitInput<'a> {
    pub(super) fn len(self) -> usize {
        match self { Self::Order(order) => order.len(), Self::Report(r) => r.len() }
    }

    pub(super) fn valid(self, scope: Scope) -> bool {
        match self {
            Self::Order(order) => scope.valid(order.connectivity()),
            Self::Report(r) => scope.valid_counts(r.interior_count(), r.closed_count(), r.hole_count()),
        }
    }

    /// 闭合只取声明位。不存在的轮廓返回 None，已核表内部缺项则拒绝。
    pub(super) fn contour(self, i: usize) -> Result<Option<(Range<usize>, ContourClosure)>> {
        match self {
            Self::Order(order) => {
                let wire = order.wire();
                let Some(ids) = wire.contour_source_range(i) else { return Ok(None); };
                let src = wire.source(ids.start).ok_or_else(rejected)?;
                require(src.contour == i)?;
                Ok(Some((ids, src.closure)))
            }
            Self::Report(r) if i >= r.contour_count() => Ok(None),
            Self::Report(r) => r.contour(i).map(Some).ok_or_else(rejected),
        }
    }

    pub(super) fn source_range(self, id: usize) -> Option<Range<usize>> {
        match self { Self::Order(order) => order.source_range(id), Self::Report(r) => r.source_range(id) }
    }

    pub(super) fn get(self, i: usize) -> Option<WireSourceVisit<'a>> {
        match self { Self::Order(order) => order.get(i), Self::Report(report) => report.get(i) }
    }

    /// 只重计当前来源的本体和实际驻留。取消状态在建表或量测入口另计。
    pub(super) fn borrowed_bytes(self) -> Result<u64> {
        match self {
            Self::Order(order) => order.borrowed_bytes(),
            Self::Report(report) => report.allocation_bytes()?
                .checked_add(size_of_val(report) as u64).ok_or_else(capacity_error),
        }
    }
}
