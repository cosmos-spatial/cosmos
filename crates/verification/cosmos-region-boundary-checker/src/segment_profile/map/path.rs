//! 两类源只在路径坐标、单对入口、实值比较与参数存储上不同。

use super::{collect::{self, Ordered}, result::ClearanceObstacle};
use super::super::{ClearanceParameter, CheckedProfile, entry};
use crate::arc_profile::{self, ArcClearanceParameter, CheckedArcProfile};
use crate::clearance_bounds::Source;
use crate::error::{cancel_at, rejected};
use core::cmp::Ordering;
use cosmos_foundation::{CancellationToken, ErrorStage, Result};
use cosmos_pointset_checker::Point;
use cosmos_region_boundary::{arc_profile::{CircularSource, CircleTraversal}, segment_profile::Query};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use cosmos_support_checker::DirectedFragment;

/// 路径只决定结果中的参数类型与组头解释。该模块不在门面再导出。
pub trait Path: Copy {
    type Parameter: Copy + super::locate::Coordinate;
    const WIDTH: usize;
    fn read(head: super::codec::Head<'_>) -> Option<Self::Parameter>;
}

#[derive(Clone, Copy)]
pub(super) struct Row<P> {
    pub parameter: P,
    pub at: Ordering,
    pub after: Option<Ordering>,
}

pub(super) trait Batch: Path {
    type Profile;
    const MAX_KNOTS: usize;
    type Encoding: AsRef<[u64]>;

    fn validate(self) -> Result<()>;
    fn controls(outer: u64) -> Result<u64>;
    fn encode(t: Self::Parameter) -> Result<Self::Encoding>;
    fn same(x: Self::Parameter, y: Self::Parameter) -> bool;
    fn length(p: &Self::Profile) -> usize;
    fn knot(p: &Self::Profile, i: usize) -> Result<Row<Self::Parameter>>;
    fn collect<'l, T: Copy + Into<ClearanceObstacle>>(
        self, targets: &[T], ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    ) -> Result<Ordered<'l, Self>>;
}

/// 首次进入精确路径时才申请。所有后继目标及排序借同一字区，每次借用都短于表的寿命。
pub(in crate::segment_profile) fn workspace<'a, 'l>(
    owner: &'a mut Option<BudgetedScratch<'l, u32>>, count: fn() -> Result<usize>,
    ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<&'a mut [u32]> {
    if owner.is_none() {
        *owner = Some(BudgetedScratch::try_allocate_filled(ledger, count()?, 0, cancel)
            .map_err(cancel_at(ErrorStage::ResourceAdmission))?);
    }
    Ok(owner.as_mut().ok_or_else(rejected)?.as_mut_slice())
}

impl Batch for [Point; 2] {
    type Profile = CheckedProfile;
    const MAX_KNOTS: usize = cosmos_region_boundary::segment_profile::MAX_EVENTS;
    type Encoding = [u64; 8];

    fn validate(self) -> Result<()> { Ok(()) }
    fn controls(outer: u64) -> Result<u64> { entry::controls(outer) }
    fn encode(t: ClearanceParameter) -> Result<Self::Encoding> { super::codec::parameter(t.0) }
    fn same(x: ClearanceParameter, y: ClearanceParameter) -> bool { x.0 == y.0 }
    fn length(p: &CheckedProfile) -> usize { p.knots().len() }
    fn knot(p: &CheckedProfile, i: usize) -> Result<Row<ClearanceParameter>> {
        let k = p.knots().get(i).ok_or_else(rejected)?;
        Ok(Row { parameter: k.parameter(), at: k.at(), after: k.after() })
    }

    fn collect<'l, T: Copy + Into<ClearanceObstacle>>(
        self, targets: &[T], ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    ) -> Result<Ordered<'l, Self>> {
        use cosmos_region_boundary::segment_profile::{Exact, Parameter};
        let ends = [0, 1].map(|n| ClearanceParameter(Parameter::ratio(n, 1)));
        let bounds = Source::line(self)?;
        let mut words = None;
        collect::collect::<Self, _>(ends, targets, ledger, cancel, &mut words,
            |target, owner| {
                let query = Query::from_support(self, target.support, target.threshold_nm)?;
                if let Some(result) = entry::by_bound(bounds, query)? { return Ok(result); }
                let buffer = workspace(owner, Exact::words, ledger, cancel)?;
                entry::checked_profile(query, &mut Exact::new(buffer, cancel), cancel)
            },
            |a, b, owner| {
                let buffer = owner.as_mut().ok_or_else(rejected)?.as_mut_slice();
                Exact::new(buffer, cancel).compare(a.0, b.0)
            },
        )
    }
}

trait Circular: Path<Parameter = ArcClearanceParameter> {
    fn circular(self) -> CircularSource;
}

impl Circular for DirectedFragment {
    fn circular(self) -> CircularSource { CircularSource::Arc(self) }
}

impl Circular for CircleTraversal {
    fn circular(self) -> CircularSource { CircularSource::Traversal(self) }
}

impl<S: Circular> Batch for S {
    type Profile = CheckedArcProfile;
    const MAX_KNOTS: usize = arc_profile::MAX_KNOTS;
    type Encoding = [u64; 10];

    fn validate(self) -> Result<()> { self.circular().validate() }
    fn controls(outer: u64) -> Result<u64> { arc_profile::controls(outer) }
    fn encode(t: ArcClearanceParameter) -> Result<Self::Encoding> { super::codec::arc_parameter(t) }
    fn same(x: ArcClearanceParameter, y: ArcClearanceParameter) -> bool {
        x.chart == y.chart && x.root == y.root
    }
    fn length(p: &CheckedArcProfile) -> usize { p.knots().len() }
    fn knot(p: &CheckedArcProfile, i: usize) -> Result<Row<ArcClearanceParameter>> {
        let k = p.knots().get(i).ok_or_else(rejected)?;
        Ok(Row { parameter: k.parameter(), at: k.at(), after: k.after() })
    }

    fn collect<'l, T: Copy + Into<ClearanceObstacle>>(
        self, targets: &[T], ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    ) -> Result<Ordered<'l, Self>> {
        use cosmos_region_boundary::arc_profile::{Exact, Query};
        let source = self.circular();
        let ends = arc_profile::endpoints(source)?;
        let bounds = Source::circular(source)?;
        let mut words = None;
        collect::collect::<Self, _>(ends, targets, ledger, cancel, &mut words,
            |target, owner| {
                let query = Query::on_path(source, target.support, target.threshold_nm)?;
                if let Some(order) = bounds.classify(query.target(), query.threshold())? {
                    return arc_profile::constant(query, ends, order);
                }
                let buffer = workspace(owner, Exact::words, ledger, cancel)?;
                arc_profile::checked_profile(query, &mut Exact::new(buffer, cancel), cancel)
            },
            |a, b, owner| match a.chart.cmp(&b.chart) {
                Ordering::Equal => {
                    let buffer = owner.as_mut().ok_or_else(rejected)?.as_mut_slice();
                    Exact::new(buffer, cancel).compare(a.root, b.root)
                }
                order => Ok(order),
            },
        )
    }
}
