//! 仅区分实际持有经过表的两种对象。范围和筛选仍由同一个窗口绑定。
use super::{PublishedWireSourceOrder, PublishedWireVisitReport, Result, Scope, WireSourceVisit, capacity_error};
use core::mem::size_of_val;

#[derive(Clone, Copy)]
pub(in crate::publication::measure) enum VisitInput<'a> {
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
    pub(super) fn valid(self, scope: Scope, end: usize) -> bool {
        match self {
            Self::Order(order) => end <= order.len() && scope.valid(order.connectivity()),
            Self::Report(r) => end <= r.len()
                && scope.valid_counts(r.interior_count(), r.closed_count(), r.hole_count()),
        }
    }

    pub(super) fn get(self, i: usize) -> Option<WireSourceVisit<'a>> {
        match self { Self::Order(order) => order.get(i), Self::Report(report) => report.get(i) }
    }

    /// 只重计当前来源的本体和实际驻留。取消状态在统一量测入口另计。
    pub(in crate::publication::measure) fn borrowed_bytes(self) -> Result<u64> {
        match self {
            Self::Order(order) => order.borrowed_bytes(),
            Self::Report(report) => report.allocation_bytes()?
                .checked_add(size_of_val(report) as u64).ok_or_else(capacity_error),
        }
    }
}
