use super::{RegionPointLocation, RegionPointLocationCost, RegionPointLocations, batch, circle_boxes, edges::Edges, linear, native, rational_circle};
use crate::{PublishedRegion, error::{cancel_at, capacity_error, observe_at}, region_boolean::WORKING_SET_LIMIT};
use cosmos_foundation::{CancellationState, CancellationToken, Error, ErrorStage, Result};
use cosmos_intersection::{FragmentInputLimbs, HorizontalWorkspace, HorizontalWorkspaceCapacity, ReborrowedFragment,
    ReborrowedFragmentView};
use cosmos_memory::{BufferLayout, Building};
use cosmos_pointset_checker::Point;
use cosmos_runtime::{BudgetedBuffer, BudgetedScratch, PreparedResult, ResourceLedger, resource_entry_control_cost,
    shared_result_control_cost};
use core::mem::{size_of, size_of_val};

/// 单点定位保留同一次调用的借用、取消与受控暂存，无批量索引和结果 owner。
pub fn locate_region(region: &PublishedRegion, point: Point, cancel: CancellationToken<'_>, outer: u64)
    -> Result<RegionPointLocation>
{
    observe_at(cancel, ErrorStage::InputValidation)?;
    let ledger = admission(region, size_of::<Point>(), outer, false, WORKING_SET_LIMIT, cancel)?;
    let outcome = one(region, [point.x(), point.y()], &ledger, cancel);
    ledger.seal()?;
    let outcome = outcome?;
    observe_at(cancel, ErrorStage::Commit)?;
    Ok(outcome)
}

pub(crate) fn one(region: &PublishedRegion, point: [i32; 2], ledger: &ResourceLedger, cancel: CancellationToken<'_>)
    -> Result<RegionPointLocation>
{
    if region.edge_count() == 0 { return Ok(RegionPointLocation::Exterior); }
    if native::can_try(region) {
        observe_at(cancel, ErrorStage::CandidateConstruction)?;
        let location = native::locate(region, point, cancel).map_err(cancel_at(ErrorStage::CandidateConstruction))?;
        if let Some(location) = location { return Ok(location); }
    }
    with_workspace(Edges::All(region), ledger, cancel, |ws| linear::scan(region, point, ws, cancel))
}

/// 批量定位在提交前释放幅值与索引，冻结的结果载荷无需复制，附接控制块后一次交付。
pub fn locate_region_batch(region: &PublishedRegion, points: &[Point], cancel: CancellationToken<'_>, outer: u64)
    -> Result<RegionPointLocations>
{
    observe_at(cancel, ErrorStage::InputValidation)?;
    let ledger = admission(region, size_of_val(points), outer, true, WORKING_SET_LIMIT, cancel)?;
    run(region, points, &ledger, cancel, || {})
}

fn run(region: &PublishedRegion, points: &[Point], ledger: &ResourceLedger, cancel: CancellationToken<'_>,
    before_commit: impl FnOnce()) -> Result<RegionPointLocations>
{
    run_locations(points.len(), ledger, 0, cancel, before_commit, |output| {
        if !points.is_empty() && region.edge_count() != 0 { populate(region, points, output, ledger, cancel)?; }
        Ok(())
    })
}

/// 几何填表完成并释放自身暂存后，两个定位入口共用同一冻结、提交和失败退账路径。
pub(super) fn run_locations(
    len: usize, ledger: &ResourceLedger, preparation_peak: u64, cancel: CancellationToken<'_>,
    before_commit: impl FnOnce(), populate: impl FnOnce(&mut [u8]) -> Result<()>,
) -> Result<RegionPointLocations> {
    let outcome = prepare(len, ledger, cancel, populate).and_then(|prepared| {
        let snapshot = ledger.snapshot();
        let cost = RegionPointLocationCost {
            borrowed_bytes: snapshot.borrowed,
            peak_controlled_bytes: snapshot.high_water.max(preparation_peak),
            result_allocation_bytes: prepared.allocation_bytes(),
        };
        before_commit();
        observe_at(cancel, ErrorStage::Commit)?;
        let words = prepared.finish_for_return().map_err(|(error, _)| error)?;
        Ok(RegionPointLocations { words, cost })
    });
    if outcome.is_err() { ledger.seal()?; }
    outcome
}

fn prepare<'l>(len: usize, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    populate: impl FnOnce(&mut [u8]) -> Result<()>,
) -> Result<PreparedResult<'l, u8>> {
    observe_at(cancel, ErrorStage::ResourceAdmission)?;
    let count = u64::try_from(len).map_err(|_| capacity_error())?;
    let mut result = BudgetedBuffer::try_allocate(ledger, BufferLayout::for_capacity(count)?)?;
    {
        let mut loan = result.loan();
        observe_at(cancel, ErrorStage::CandidateConstruction)?;
        loan.fill_to(len, RegionPointLocation::Exterior as u8, cancel)
            .map_err(cancel_at(ErrorStage::CandidateConstruction))?;
        populate(loan.as_mut_slice())?;
    }
    observe_at(cancel, ErrorStage::ResourceAdmission)?;
    let frozen = result.freeze(len).map_err(|(error, _)| error)?;
    frozen.try_prepare_shared().map_err(|(error, _)| error)
}

pub(crate) fn populate(region: &PublishedRegion, points: &[Point], output: &mut [u8], ledger: &ResourceLedger,
    cancel: CancellationToken<'_>) -> Result<()>
{
    let remaining = if native::can_try(region) {
        circle_boxes::locate(region, points, output, ledger, cancel).map_err(cancel_at(ErrorStage::CandidateConstruction))?
    } else { None };
    let edges = match &remaining {
        Some(unread) if unread.as_slice().is_empty() => return Ok(()),
        Some(unread) => Edges::Remaining(region, unread.as_slice()),
        // 盒树耗尽时可能有已写序号。全边路径覆盖全部字节，合成不读取此前结果。
        None => Edges::All(region),
    };
    with_workspace(edges, ledger, cancel, |ws| batch::index(edges, points, output, ledger, ws, cancel))
}

fn with_workspace<T>(edges: Edges<'_>, ledger: &ResourceLedger, cancel: CancellationToken<'_>,
    run: impl FnOnce(&mut HorizontalWorkspace<'_, '_>) -> Result<T>) -> Result<T>
{
    observe_at(cancel, ErrorStage::ResourceAdmission)?;
    let plan = || -> Result<_> {
        let mut bits = 32;
        for i in 0..edges.len() {
            bits = bits.max(edges.read(i, cancel)?.maximum_component_bits(cancel)?);
        }
        HorizontalWorkspaceCapacity::new(bits)
    };
    let plan = plan().map_err(cancel_at(ErrorStage::ResourceAdmission))?;
    let mut words = BudgetedScratch::try_allocate_filled(ledger, plan.words(), 0u32, cancel)
        .map_err(cancel_at(ErrorStage::ResourceAdmission))?;
    observe_at(cancel, ErrorStage::CandidateConstruction)?;
    let mut ws = HorizontalWorkspace::new(words.as_mut_slice(), &plan, cancel)?;
    run(&mut ws).map_err(cancel_at(ErrorStage::CandidateConstruction))
}

fn admission(region: &PublishedRegion, inputs: usize, outer: u64, is_batch: bool, limit: u64,
    cancel: CancellationToken<'_>) -> Result<ResourceLedger>
{
    observe_at(cancel, ErrorStage::ResourceAdmission)?;
    let borrowed = region.borrowed_bytes()?.checked_add(u64::try_from(inputs).map_err(|_| capacity_error())?)
        .and_then(|total| total.checked_add(size_of::<CancellationState>() as u64))
        .ok_or_else(capacity_error)?;
    ResourceLedger::new(borrowed, control(outer, is_batch)?, limit, limit)
}

pub(crate) fn control(outer: u64, is_batch: bool) -> Result<u64> {
    use cosmos_numeric::{RationalRef, RationalSlot, RadicalRef};
    use cosmos_intersection::{PrimitiveFragment, MonotoneBranch};
    // 相同幅值按既有 owner 单账。固定费用覆盖同时活跃的原边、重借描述、截线与比较参数。
    let arithmetic = size_of::<(
        [ResourceLedger; 2], [FragmentInputLimbs<'_>; 6], [ReborrowedFragment<'_>; 6],
        [ReborrowedFragmentView<'_, '_>; 4], [PrimitiveFragment<'_, '_, '_>; 8], [MonotoneBranch; 12],
        [HorizontalWorkspaceCapacity; 3], [HorizontalWorkspace<'_, '_>; 4], [RationalRef<'_, '_>; 32],
        [RationalSlot<'_>; 24], [RadicalRef<'_, '_, '_>; 24], [BudgetedScratch<'_, u32>; 3],
        [Error; 16], [usize; 128], [CancellationToken<'_>; 24], [Edges<'_>; 8],
    )>() as u64;
    let batch = if is_batch { size_of::<(
        [BudgetedScratch<'_, batch::Query>; 3], [BudgetedScratch<'_, batch::Span>; 3], [BudgetedScratch<'_, batch::Height>; 3],
        [BudgetedScratch<'_, super::levels::Entry>; 3], [BudgetedScratch<'_, batch::Coefficients<'_>>; 3],
        [BudgetedBuffer<'_, u8, Building>; 3], [PreparedResult<'_, u8>; 3], [Result<RegionPointLocations>; 3],
        [batch::Span; 8], [batch::Query; 10], [super::levels::Entry; 10], [usize; 96],
    )>() as u64 } else { 0 };
    let shared = if is_batch { shared_result_control_cost::<u8>()? } else { 0 };
    let circle_boxes = if is_batch { circle_boxes::control_bytes() } else { 0 };
    let circle = if is_batch { native::control_bytes().max(rational_circle::control_bytes()) } else { native::control_bytes() };
    [outer, arithmetic, circle, batch, circle_boxes, shared, resource_entry_control_cost::<u8>()?]
        .into_iter().try_fold(0, |total, part| u64::checked_add(total, part).ok_or_else(capacity_error))
}

#[cfg(test)]
mod tests;
