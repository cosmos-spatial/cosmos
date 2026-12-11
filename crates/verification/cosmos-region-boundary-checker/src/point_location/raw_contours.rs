//! 原始闭直边查询的输入、账目和原序输出。

mod borrowed;
mod index;
mod winding;

use super::{RegionPointLocation, RegionPointLocations, entry::run_locations};
use crate::{error::{cancel_at, capacity_error, observe, observe_at}, region_boolean::WORKING_SET_LIMIT};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, ErrorStage, Result};
use cosmos_intersection::{FillRule, try_sort};
use cosmos_memory::Building;
use cosmos_pointset_checker::Point;
use cosmos_runtime::{BudgetedBuffer, BudgetedScratch, PreparedResult, ResourceLedger,
    resource_entry_control_cost, shared_result_control_cost};
use core::mem::size_of;

type Query = ([i32; 2], usize);

struct Admission {
    ledger: ResourceLedger,
    preparation_peak: u64,
}

/// @brief 按原序定位闭直边填充材料，支持源重边、相交和折返。
/// @pre 与 SDK 共用 P0 坐标、隐式首尾连接和相邻顶点不相等合同。
/// @post 只交付自持三态，不保留原点、临时索引或取消令牌。空查询仍核验轮廓。
/// @thread_safety 账目、排序和结果暂存均归本次调用。
pub fn locate_filled_contours_batch(
    contours: &[&[Point]], rule: FillRule, points: &[Point], cancel: CancellationToken<'_>, outer: u64,
) -> Result<RegionPointLocations> {
    observe_at(cancel, ErrorStage::InputValidation)?;
    let count = validate(contours, cancel)?;
    observe_at(cancel, ErrorStage::ResourceAdmission)?;
    let admitted = admission(contours, points, outer, WORKING_SET_LIMIT, cancel)?;
    run(contours, count, rule, points, &admitted, cancel, || {})
}

fn validate(contours: &[&[Point]], cancel: CancellationToken<'_>) -> Result<usize> {
    let mut count = 0usize;
    for (index, vertices) in contours.iter().enumerate() {
        observe_at(cancel, ErrorStage::InputValidation)?;
        let invalid = || Error { code: ErrorCode::ContractMismatch, stage: Some(ErrorStage::InputValidation),
            input_index: Some(index as u64) };
        if vertices.len() < 2 || vertices.first() == vertices.last() { return Err(invalid()); }
        for edge in vertices.windows(2) {
            observe_at(cancel, ErrorStage::InputValidation)?;
            if edge[0] == edge[1] { return Err(invalid()); }
        }
        count = count.checked_add(vertices.len()).ok_or_else(capacity_error)?;
    }
    Ok(count)
}

fn admission(
    contours: &[&[Point]], points: &[Point], outer: u64, limit: u64, cancel: CancellationToken<'_>,
) -> Result<Admission> {
    let fixed = size_of::<(
        [Admission; 2], [Error; 16], [CancellationToken<'_>; 16], [usize; 96], [Query; 8],
        [BudgetedScratch<'_, Query>; 3], [BudgetedBuffer<'_, u8, Building>; 3],
        [PreparedResult<'_, u8>; 3], [Result<RegionPointLocations>; 4],
    )>() as u64;
    let control = [outer, fixed, borrowed::control_bytes(), index::control_bytes(), winding::control_bytes(),
        resource_entry_control_cost::<u8>()?, shared_result_control_cost::<u8>()?]
        .into_iter().try_fold(0u64, |total, part| total.checked_add(part).ok_or_else(capacity_error))?;
    let (bytes, preparation_peak) = borrowed::measure(contours, points, control, limit, cancel)
        .map_err(cancel_at(ErrorStage::ResourceAdmission))?;
    let ledger = ResourceLedger::new(bytes, control, limit, limit)?;
    Ok(Admission { ledger, preparation_peak })
}

fn run(
    contours: &[&[Point]], count: usize, rule: FillRule, points: &[Point], admitted: &Admission,
    cancel: CancellationToken<'_>, before_commit: impl FnOnce(),
) -> Result<RegionPointLocations> {
    run_locations(points.len(), &admitted.ledger, admitted.preparation_peak, cancel, before_commit, |out| {
        populate(contours, count, rule, points, out, &admitted.ledger, cancel)
            .map_err(cancel_at(ErrorStage::CandidateConstruction))
    })
}

fn populate(
    contours: &[&[Point]], count: usize, rule: FillRule, points: &[Point], out: &mut [u8],
    ledger: &ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<()> {
    if count == 0 || points.is_empty() { return Ok(()); }
    let tree = index::EdgeTree::build(contours, count, ledger, cancel)?;
    let mut queries = BudgetedScratch::try_allocate(ledger, points.len())?;
    for (ordinal, point) in points.iter().enumerate() {
        observe(cancel)?;
        queries.push((xy(*point), ordinal))?;
    }
    let queries = queries.as_mut_slice();
    try_sort(queries, |a, b| { observe(cancel)?; Ok(a.0.cmp(&b.0)) })?;

    let mut previous = None;
    let mut answer = RegionPointLocation::Exterior;
    let mut rays = winding::Rays::new(ledger, count)?;
    for &(point, ordinal) in queries.iter() {
        observe(cancel)?;
        if previous != Some(point) {
            let mut turns = 0;
            rays.reset();
            tree.for_ray(point, cancel, |start, end| {
                turns += winding::accumulate(start, end, point, &mut rays)?;
                Ok(())
            })?;
            answer = rays.location(turns, rule, cancel)?;
            previous = Some(point);
        }
        out[ordinal] = answer as u8;
    }
    Ok(())
}

fn xy(point: Point) -> [i32; 2] { [point.x(), point.y()] }

#[cfg(test)]
mod tests;
