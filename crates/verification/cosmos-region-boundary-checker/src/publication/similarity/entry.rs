use super::{RegionSimilarity, RegionSimilarityCost, SimilarityOrientation, general, numeric, parameter::ParameterValues, translate, uniform};
use super::super::{PublishedRegion, PreparedRegion, empty_region_control_bytes, prepare_empty_region};
use crate::{error::{cancel_at, capacity_error, observe_at}, region_boolean::WORKING_SET_LIMIT};
use cosmos_foundation::{CancellationState, CancellationToken, ErrorStage, Result};
use cosmos_runtime::{LedgerSnapshot, ResourceLedger, preparation_extension_control_cost};
use core::mem::{size_of, size_of_val};

/// 签发实际给定发布持有者的规范像。参数检查和结果迁移共用本次账目。
/// 先观察取消，全部暂存在最后一次取消检查前归还。结果不借源、参数或账目。
pub fn transform_published_region(
    source: &PublishedRegion, transform: RegionSimilarity<'_>, cancel: CancellationToken<'_>, outer: u64,
) -> Result<(PublishedRegion, RegionSimilarityCost)> {
    observe_at(cancel, ErrorStage::InputValidation)?;
    let borrowed = borrowed_bytes(source, transform)?;
    observe_at(cancel, ErrorStage::ResourceAdmission)?;
    let ledger = ResourceLedger::new(borrowed, control(outer)?, WORKING_SET_LIMIT, WORKING_SET_LIMIT)?;
    execute(source, transform, &ledger, cancel, |_| {}, || {})
}

pub(super) fn borrowed_bytes(source: &PublishedRegion, transform: RegionSimilarity<'_>) -> Result<u64> {
    let bytes = source.borrowed_bytes()?.checked_add(size_of::<CancellationState>() as u64)
        .ok_or_else(capacity_error)?;
    let ParameterValues::Limbs(values) = transform.values else { return Ok(bytes); };
    let data = source.payload();
    let slices = values.into_iter().flat_map(|value| [value.numerator, value.denominator])
        .chain(core::iter::once(data.words));
    let mut spans = [[0usize; 2]; 9];
    for (slot, words) in spans.iter_mut().zip(slices) {
        if words.is_empty() { continue; }
        let start = words.as_ptr() as usize;
        *slot = [start, start.checked_add(size_of_val(words)).ok_or_else(capacity_error)?];
    }
    // 参数可复用同一分母或直接借源幅值。按实际地址区间并集计借用，每字节只记一次。
    spans.sort_unstable();
    let mut end = 0;
    let mut union = 0usize;
    for [left, right] in spans {
        union = union.checked_add(right.saturating_sub(left.max(end))).ok_or_else(capacity_error)?;
        end = end.max(right);
    }
    let extra = union.checked_sub(size_of_val(data.words)).ok_or_else(capacity_error)?;
    bytes.checked_add(u64::try_from(extra).map_err(|_| capacity_error())?).ok_or_else(capacity_error)
}

pub(super) fn execute(
    source: &PublishedRegion, transform: RegionSimilarity<'_>, ledger: &ResourceLedger, cancel: CancellationToken<'_>,
    before_freeze: impl FnOnce(&mut [u32]), before_commit: impl FnOnce(),
) -> Result<(PublishedRegion, RegionSimilarityCost)> {
    let result = prepare(source, transform, ledger, cancel, before_freeze).and_then(|prepared| {
        let snapshot = ledger.snapshot();
        let cost = RegionSimilarityCost {
            borrowed_bytes: snapshot.borrowed,
            peak_controlled_bytes: snapshot.high_water,
            result_allocation_bytes: prepared.words.allocation_bytes(),
        };
        before_commit();
        let region = prepared.finish(cancel).map_err(cancel_at(ErrorStage::Commit))?;
        Ok((region, cost))
    });
    if result.is_err() { ledger.seal()?; }
    result
}

fn prepare<'l>(
    source: &PublishedRegion, transform: RegionSimilarity<'_>, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    before_freeze: impl FnOnce(&mut [u32]),
) -> Result<PreparedRegion<'l>> {
    if let (ParameterValues::Integers([1, 0, x, y]), SimilarityOrientation::Preserving)
        = (transform.values, transform.orientation)
    {
        if source.edge_count() == 0 { return prepare_empty_region(ledger, cancel).map_err(cancel_at(ErrorStage::CandidateConstruction)); }
        let input = source.payload();
        let shift = [i128::from(x), i128::from(y)];
        let words = translate::measure(&input, shift, cancel)
            .map_err(cancel_at(ErrorStage::CandidateConstruction))?;
        if let Some(words) = words {
            return translate::prepare(&input, shift, words, ledger, cancel, before_freeze);
        }
    }
    let values;
    let bits;
    let limbs = match transform.values {
        ParameterValues::Limbs(limbs) => limbs,
        ParameterValues::Integers(input) => {
            values = input;
            bits = input.map(|x| {
                let n = x.unsigned_abs();
                [n as u32, (n >> 32) as u32]
            });
            let [a, b, x, y] = &bits;
            [numeric::integer_input(values[0], a), numeric::integer_input(values[1], b),
                numeric::integer_input(values[2], x), numeric::integer_input(values[3], y)]
        }
    };
    let input = source.payload();
    observe_at(cancel, ErrorStage::InputValidation)?;
    if transform.orientation == SimilarityOrientation::Preserving
        && (input.shape.edges == 0 || !input.edge_is_segment(0)?)
        && let Some(scale) = uniform::Scale::from_parameters(limbs)
    {
        extend_control(ledger, uniform::control()?, cancel)?;
        if input.shape.edges == 0 {
            return prepare_empty_region(ledger, cancel).map_err(cancel_at(ErrorStage::CandidateConstruction));
        }
        return uniform::prepare(&input, scale, ledger, cancel, before_freeze);
    }
    extend_control(ledger, general::control()?, cancel)?;
    general::prepare(&input, limbs, transform.orientation, ledger, cancel, before_freeze)
}

fn extend_control(ledger: &ResourceLedger, path_control: u64, cancel: CancellationToken<'_>) -> Result<()> {
    observe_at(cancel, ErrorStage::ResourceAdmission)?;
    let admission = ledger.snapshot();
    let additional = path_control.saturating_sub(translate::control());
    let fixed = admission.exit.checked_add(additional).ok_or_else(capacity_error)?;
    // 每条执行路径在首次动态申请前扩充同一账目。
    ledger.extend_preparation(admission.borrowed, fixed, admission.reserved)
}

pub(super) fn control(outer: u64) -> Result<u64> {
    let entry = size_of::<(
        [&PublishedRegion; 4], [RegionSimilarity<'_>; 4], [CancellationToken<'_>; 8],
        [Result<PreparedRegion<'_>>; 4], [Result<(PublishedRegion, RegionSimilarityCost)>; 4],
        [ResourceLedger; 2], [LedgerSnapshot; 2], [u64; 12], [[usize; 2]; 12],
        [[cosmos_intersection::RationalInputLimbs<'_>; 4]; 2], [uniform::Scale; 2],
    )>() as u64;
    [entry, outer, empty_region_control_bytes()?, translate::control(), preparation_extension_control_cost().ok_or_else(capacity_error)?]
        .into_iter().try_fold(0u64, |a, b| a.checked_add(b).ok_or_else(capacity_error))
}
