use super::{
    canonical::{self, Ties}, certify, components::{self, Components, Rays},
    evaluate::{Evaluator, integer, rational, value_bits}, result::{PointRegionDistanceCost, PointRegionDistances},
    exterior::{Exterior, Seed}, scope::Scope, store::Store, support::Support, target::Target, verify,
    super::{line_projection::scalar::{Numbers, Value}, payload::Directory},
};
use crate::{
    PublishedRegion, RegionPointLocation, error::{cancel_at, capacity_error, observe, observe_at, rejected, require},
    point_location, region_boolean::WORKING_SET_LIMIT,
};
use cosmos_foundation::{CancellationState, CancellationToken, ErrorStage, Result};
use cosmos_intersection::{FragmentInputLimbs, RationalInputLimbs};
use cosmos_memory::{BufferLayout, Building, Frozen};
use cosmos_numeric::{FieldStorage, NaturalCapacity, RationalRef, RationalSlot};
use cosmos_pointset_checker::Point;
use cosmos_runtime::{BudgetedBuffer, BudgetedScratch, PreparedResult, ResourceLedger, shared_result_control_cost};
use core::cmp::Ordering::Equal;
use core::mem::{size_of, size_of_val};

pub(super) const OUTSIDE: u8 = RegionPointLocation::Exterior as u8;
pub(super) const ZERO: RationalInputLimbs<'static> = RationalInputLimbs {
    sign: cosmos_numeric::IntegerSign::Zero, numerator: &[], denominator: &[1],
};

/// 一次借用已发布区域与整纳米查询，按原序签发独立持有的精确最近材料。
/// 计算过程不可部分提交。源和查询缓冲的借用与同批工作、检查及结果统一计量。
pub fn distance_to_published_region(
    region: &PublishedRegion, points: &[Point], cancel: CancellationToken<'_>, outer: u64,
) -> Result<PointRegionDistances> {
    query(region, points, Target::Material, cancel, outer)
}

/// 精确求到全部真实发布边界的平方距与全部见证。材料内部与孔内部同样查询原边。
pub fn distance_to_published_boundary(
    region: &PublishedRegion, points: &[Point], cancel: CancellationToken<'_>, outer: u64,
) -> Result<PointRegionDistances> {
    query(region, points, Target::Boundary, cancel, outer)
}

fn query(
    region: &PublishedRegion, points: &[Point], target: Target, cancel: CancellationToken<'_>, outer: u64,
) -> Result<PointRegionDistances> {
    observe_at(cancel, ErrorStage::InputValidation)?;
    let ledger = admission(region, points, target, cancel, outer, WORKING_SET_LIMIT)?;
    execute(region, points, &ledger, target, cancel, true, |_| {}, || {})
}

fn admission(
    region: &PublishedRegion, points: &[Point], target: Target, cancel: CancellationToken<'_>, outer: u64, limit: u64,
) -> Result<ResourceLedger> {
    observe_at(cancel, ErrorStage::ResourceAdmission)?;
    let borrowed = region.borrowed_bytes()?.checked_add(size_of_val(points) as u64)
        .and_then(|n| n.checked_add(size_of::<CancellationState>() as u64)).ok_or_else(capacity_error)?;
    ResourceLedger::new(borrowed, control(outer, target, points.len() != 1)?, limit, limit)
}

#[derive(Default)]
struct Work { evaluated_edges: usize, checked_edges: usize, localized: usize, indexed: usize }

fn execute(
    source: &PublishedRegion, points: &[Point], ledger: &ResourceLedger, target: Target, cancel: CancellationToken<'_>,
    local: bool, before_freeze: impl FnOnce(&mut Store<'_, u32>), before_commit: impl FnOnce(),
) -> Result<PointRegionDistances> {
    let answer = prepare(source, points, ledger, target, cancel, local, before_freeze).and_then(|(owner, work)| {
        let snapshot = ledger.snapshot();
        let cost = PointRegionDistanceCost {
            borrowed_bytes: snapshot.borrowed, peak_controlled_bytes: snapshot.high_water,
            result_allocation_bytes: owner.allocation_bytes(),
            evaluated_edges: work.evaluated_edges, checked_edges: work.checked_edges,
            localized_queries: work.localized, indexed_queries: work.indexed,
        };
        before_commit();
        observe_at(cancel, ErrorStage::Commit)?;
        let words = owner.finish_for_return().map_err(|(error, _)| error)?;
        Ok(PointRegionDistances { words, count: points.len(), cost })
    });
    if answer.is_err() { ledger.seal()?; }
    answer
}

pub(super) struct Computational<'l, 'c> {
    evaluator: Evaluator<'l>,
    pub(super) numbers: Numbers<'l, 'c>,
    rays: Option<Rays<'l>>,
}

impl<'l, 'c> Computational<'l, 'c> {
    fn new(source: &PublishedRegion, ledger: &'l ResourceLedger, rays: bool, cancel: CancellationToken<'c>) -> Result<Self> {
        let mut k = 32u64;
        for edge in 0..source.edge_count() {
            k = k.max(source.edge_input(edge, cancel)?.maximum_component_bits(cancel)?);
        }
        let bits = value_bits(k)?;
        let slots = NaturalCapacity::for_max_bits(bits)?.limb_capacity();
        Ok(Self {
            evaluator: Evaluator::new(slots, ledger, cancel)?,
            numbers: Numbers::new(bits, ledger, cancel)?,
            rays: rays.then(|| Rays::new(k, ledger, cancel)).transpose()?,
        })
    }

    pub(super) fn rays(&mut self) -> Result<&mut Rays<'l>> { self.rays.as_mut().ok_or_else(rejected) }

    pub(super) fn visit(
        &mut self, source: &PublishedRegion, scope: Scope, exterior: Option<&Exterior<'_>>,
        xy: [i32; 2], q: [RationalInputLimbs<'_>; 2], checked: bool,
        mut offer: impl FnMut(Value<'_>, Support<'_>, &mut Numbers<'_, '_>) -> Result<()>,
    ) -> Result<usize> {
        let cancel = self.numbers.cancel;
        let mut visit = |index| {
            let input = source.edge_input(index, cancel)?;
            self.evaluator.edge(&input, q, checked, &mut self.numbers, &mut offer)
        };
        match scope {
            Scope::Hole(component) => {
                let area = components::hole(source, component)?;
                for edge in area.members() {
                    if checked { require(source.edge(edge).ok_or_else(rejected)?.right_component == component)?; }
                    visit(edge)?;
                }
                Ok(area.member_count())
            }
            Scope::Exterior(seed) => {
                let index = exterior.ok_or_else(rejected)?;
                index.emit(xy, seed.upper, checked, cancel, visit)
            }
            Scope::Full => {
                for edge in 0..source.edge_count() { visit(edge)?; }
                Ok(source.edge_count())
            }
        }
    }
}

fn prepare<'l>(
    source: &PublishedRegion, points: &[Point], ledger: &'l ResourceLedger, target: Target, cancel: CancellationToken<'_>,
    local: bool, before_freeze: impl FnOnce(&mut Store<'_, u32>),
) -> Result<(PreparedResult<'l, u32>, Work)> {
    let admission = cancel_at(ErrorStage::ResourceAdmission);
    let construction = cancel_at(ErrorStage::CandidateConstruction);
    let validation = cancel_at(ErrorStage::CandidateValidation);
    let material = target == Target::Material;
    let locations = material.then(|| locate_material(source, points, ledger, cancel)).transpose()?;
    let locations = locations.as_ref().map(|values| values.as_slice());
    let mut has_candidates = !material && !points.is_empty();
    if let Some(locations) = locations {
        for &location in locations {
            observe_at(cancel, ErrorStage::CandidateConstruction)?;
            has_candidates |= location == OUTSIDE;
        }
    }
    let mut calc = (source.edge_count() != 0 && has_candidates)
        .then(|| Computational::new(source, ledger, material, cancel))
        .transpose().map_err(admission)?;
    let exterior = (local && points.len() > 1 && calc.is_some())
        .then(|| Exterior::new(source, target, ledger, cancel)).transpose().map_err(construction)?.flatten();
    let mut index = (material && local && calc.is_some() && exterior.is_none()).then(|| Components::new(source, points.len(), ledger, cancel))
        .transpose().map_err(construction)?;
    let mut seeds = exterior.as_ref().map(|_| BudgetedScratch::try_allocate(ledger, points.len())).transpose()?;
    let mut scopes = material.then(|| BudgetedScratch::try_allocate(ledger, points.len())).transpose()?;
    let mut work = Work::default();
    let mut rows = Store::new(ledger)?;
    rows.append(cancel, |writer| {
        for _ in points { observe(cancel)?; writer.word(0)?; }
        Ok(())
    }).map_err(construction)?;
    let mut ties = Ties::new(ledger)?;
    for (i, &point) in points.iter().enumerate() {
        let xy = [point.x(), point.y()];
        let words = xy.map(|axis| [axis.unsigned_abs()]);
        let q = core::array::from_fn(|i| integer(xy[i], &words[i]));
        observe_at(cancel, ErrorStage::CandidateConstruction)?;
        ties.clear();
        let mut hole = None;
        let mut seed = None;
        if source.edge_count() == 0 {
            // 空材料保留查询行，没有平方距离或候选几何。
        } else if locations.is_some_and(|values| values[i] != OUTSIDE) {
            write_zero(&mut ties, q.map(rational), cancel).map_err(construction)?;
        } else {
            let calc = calc.as_mut().ok_or_else(rejected)?;
            if let Some(index) = &mut index {
                hole = index.query(source, xy, calc.rays()?, cancel).map_err(construction)?;
                work.localized = work.localized.checked_add(usize::from(hole.is_some())).ok_or_else(capacity_error)?;
            }
            if let Some(exterior) = &exterior {
                seed = Some(exterior.seed(xy, cancel).map_err(construction)?);
                work.indexed += 1;
            }
            let scope = Scope::select(hole, seed);
            let edges = calc.visit(source, scope, exterior.as_ref(), xy, q, false, |d2, support, number| ties.offer(d2, support, number))
                .map_err(construction)?;
            work.evaluated_edges = work.evaluated_edges.checked_add(edges).ok_or_else(capacity_error)?;
            let zero = if material { false } else {
                let d2 = ties.squared()?.ok_or_else(rejected)?;
                calc.numbers.cmp(d2, rational(ZERO)).map_err(construction)? == Equal
            };
            if zero {
                // 零距的整圆极角无定义，真实边上的唯一最近几何为 Q。
                write_zero(&mut ties, q.map(rational), cancel).map_err(construction)?;
            } else {
                ties.normalize(q.map(rational), &mut calc.numbers).map_err(construction)?;
            }
        }
        if let Some(scopes) = &mut scopes { scopes.push(hole)?; }
        if let Some(seeds) = &mut seeds { seeds.push(seed)?; }
        let offset = u32::try_from(rows.as_slice().len()).map_err(|_| capacity_error())?;
        rows.as_mut_slice()[i] = offset;
        ties.write(&mut rows, xy, cancel).map_err(construction)?;
    }
    drop(index);
    before_freeze(&mut rows);
    let values = rows.as_slice();
    let mut owner = BudgetedBuffer::try_allocate(ledger, BufferLayout::for_capacity(values.len() as u64)?)?;
    {
        let mut loan = owner.loan();
        loan.fill_to(values.len(), 0, cancel).map_err(construction)?;
        let out = loan.as_mut_slice();
        for (dest, src) in out.chunks_mut(256).zip(values.chunks(256)) {
            observe_at(cancel, ErrorStage::CandidateConstruction)?;
            dest.copy_from_slice(src);
        }
    }
    let frozen = owner.freeze(values.len()).map_err(|(error, _)| error)?;
    drop(rows);

    let actual = Directory { count: points.len(), words: frozen.as_slice() };
    drop(ties);
    observe_at(cancel, ErrorStage::CandidateValidation)?;
    let exterior_proof = exterior.as_ref().zip(seeds.as_ref().map(|seeds| seeds.as_slice()));
    let holes = scopes.as_ref().map(|scopes| scopes.as_slice());
    work.checked_edges = verify::verify(source, points, target, locations, holes, exterior_proof, actual, calc.as_mut(), ledger, cancel)
        .map_err(validation)?;
    drop(seeds);
    drop(exterior);
    drop(scopes);
    drop(calc);
    observe_at(cancel, ErrorStage::ResourceAdmission)?;
    let owner = frozen.try_prepare_shared().map_err(|(error, _)| error)?;
    Ok((owner, work))
}

fn locate_material<'l>(
    source: &PublishedRegion, points: &[Point], ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<BudgetedScratch<'l, u8>> {
    let mut locations = BudgetedScratch::try_allocate_filled(ledger, points.len(), OUTSIDE, cancel)
        .map_err(cancel_at(ErrorStage::ResourceAdmission))?;
    if source.edge_count() != 0 {
        if let [p] = points {
            locations.as_mut_slice()[0] = point_location::one(source, [p.x(), p.y()], ledger, cancel)? as u8;
        } else if !points.is_empty() {
            point_location::populate(source, points, locations.as_mut_slice(), ledger, cancel)?;
        }
    }
    Ok(locations)
}

fn write_zero(ties: &mut Ties<'_>, query: [Value<'_>; 2], cancel: CancellationToken<'_>) -> Result<()> {
    ties.clear();
    ties.set_distance(rational(ZERO), cancel)?;
    ties.add(Support::Point(query), cancel)
}

fn control(outer: u64, target: Target, batch: bool) -> Result<u64> {
    let local = size_of::<(
        [ResourceLedger; 2], [Point; 10], [FragmentInputLimbs<'_>; 6], [RationalInputLimbs<'_>; 20],
        [RationalRef<'_, '_>; 80], [RationalSlot<'_>; 68], [FieldStorage<'_, 21>; 5],
        [BudgetedScratch<'_, u32>; 16], [BudgetedScratch<'_, Option<usize>>; 3], [BudgetedScratch<'_, u8>; 3],
        [Option<Exterior<'_>>; 3], [Option<BudgetedScratch<'_, Option<Seed>>>; 3], [Scope; 6],
        [BudgetedBuffer<'_, u32, Building>; 3], [BudgetedBuffer<'_, u32, Frozen>; 3],
        [PreparedResult<'_, u32>; 3], [PointRegionDistances; 3], [Computational<'_, '_>; 3],
        [Support<'_>; 10], [CancellationToken<'_>; 24], [usize; 64],
    )>() as u64;
    let numeric = cosmos_support_checker::contour_event_numeric_leaf_bytes().ok_or_else(capacity_error)?;
    let location = if target == Target::Material { point_location::control(outer, batch)? } else { outer };
    let components = if target == Target::Material { components::control() } else { 0 };
    [location, local, numeric, canonical::control(), certify::control(), components,
        shared_result_control_cost::<u32>()?].into_iter()
        .try_fold(0u64, |total, cost| total.checked_add(cost).ok_or_else(capacity_error))
}

#[cfg(test)]
mod tests;
