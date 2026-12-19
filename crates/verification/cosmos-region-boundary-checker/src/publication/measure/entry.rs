use cosmos_foundation::{CancellationState, CancellationToken, ErrorStage, Result};
use cosmos_intersection::{FragmentInputLimbs, RationalInputLimbs};
use cosmos_memory::{BufferLayout, Building, Frozen, SharedBuffer};
use cosmos_numeric::dyadic::{DyadicContext, DyadicInterval, dyadic_control_bytes};
use cosmos_runtime::{BudgetedBuffer, PreparedResult, ResourceLedger, shared_result_control_cost};
use cosmos_support_checker::PublishedSupport;
use core::mem::size_of;

use super::{
    evaluate::{Certificate, evaluate},
    result::{self, MeasureCost, MeasureInterval, PublishedRegionMeasure, PublishedWireLength},
    source::Source,
};
use super::super::{PublishedRegion, PublishedRegionEdge, PublishedRegionWalk, encode::Writer, numbers::Record};
use crate::{error::{cancel_at, capacity_error, observe_at, require}, region_boolean::WORKING_SET_LIMIT};

/// 自持代数区域的有向面积和全部边界总长。实际误差宽度按两种单位分别验收。
pub fn measure_algebraic_region(
    region: &crate::algebraic::PublishedAlgebraicRegion, requested: u32, cancel: CancellationToken<'_>, outer: u64,
) -> Result<(PublishedRegionMeasure, MeasureCost)> {
    let (words, cost) = measure(Source::Algebraic(region), requested, cancel, outer)?;
    Ok((PublishedRegionMeasure(words), cost))
}

/// 只累计正长开片。共享端点不影响总长度。
pub fn measure_algebraic_curves(
    curves: &crate::algebraic::PublishedErosionCurves, requested: u32, cancel: CancellationToken<'_>, outer: u64,
) -> Result<(PublishedWireLength, MeasureCost)> {
    let (words, cost) = measure(Source::Curves(curves), requested, cancel, outer)?;
    Ok((PublishedWireLength(words), cost))
}

impl crate::PublishedContactCurves {
    /// 返回普通交接触曲段的总长度，单位纳米，宽度至多 2^-width_bits。
    pub fn measure_length(&self, width_bits: u32) -> Result<PublishedWireLength> {
        self.measure_length_with_cancel(width_bits, CancellationToken::empty())
    }

    /// 可取消的曲段长度，空曲段集返回精确零。
    pub fn measure_length_with_cancel(&self, width_bits: u32, cancel: CancellationToken<'_>) -> Result<PublishedWireLength> {
        self.measure_length_with_cost(width_bits, cancel).map(|(value, _)| value)
    }

    /// 同时返回计入本次只读源、实际暂存和结果的受控成本。
    /// 每轮按实际曲段数做线性次几何积分，幅值成本依赖精度和输入位宽。
    /// 同步借用，暂存独占。取消、预算或数值失败不交付部分结果。
    pub fn measure_length_with_cost(
        &self, width_bits: u32, cancel: CancellationToken<'_>,
    ) -> Result<(PublishedWireLength, MeasureCost)> {
        let fixed = size_of::<(
            [&Self; 3], [u32; 3], [CancellationToken<'_>; 3], [Result<(PublishedWireLength, MeasureCost)>; 3],
        )>() as u64;
        measure_published_contacts(self, width_bits, cancel, fixed)
    }
}

/// 计入调用方控制。每个已核正长原子只贡献一次长度，完整闭环也不计算面积。
pub fn measure_published_contacts(
    curves: &crate::PublishedContactCurves, requested: u32, cancel: CancellationToken<'_>, outer: u64,
) -> Result<(PublishedWireLength, MeasureCost)> {
    let (words, cost) = measure(Source::Contacts(curves), requested, cancel, outer)?;
    Ok((PublishedWireLength(words), cost))
}

pub fn measure_published_region(
    region: &PublishedRegion, requested: u32, cancel: CancellationToken<'_>, outer: u64,
) -> Result<(PublishedRegionMeasure, MeasureCost)> {
    let (words, cost) = measure(Source::Region(region), requested, cancel, outer)?;
    Ok((PublishedRegionMeasure(words), cost))
}

pub fn measure_published_wire(
    wire: &PublishedSupport, requested: u32, cancel: CancellationToken<'_>, outer: u64,
) -> Result<(PublishedWireLength, MeasureCost)> {
    let (words, cost) = measure(Source::Wire(wire), requested, cancel, outer)?;
    Ok((PublishedWireLength(words), cost))
}

pub(super) fn measure(source: Source<'_>, requested: u32, cancel: CancellationToken<'_>, outer: u64) -> Result<(SharedBuffer<u32>, MeasureCost)> {
    observe_at(cancel, ErrorStage::InputValidation)?;
    let ledger = budget(source, outer, cancel, WORKING_SET_LIMIT)?;
    execute(source, requested, &ledger, cancel, true, |_| {}, || {})
}

pub(super) fn budget(
    source: Source<'_>, outer: u64, cancel: CancellationToken<'_>, limit: u64,
) -> Result<ResourceLedger> {
    let (bytes, outer) = match source {
        Source::Algebraic(_) | Source::Curves(_) | Source::Visits(_) | Source::Run(_) => {
            let outer = match source {
                Source::Visits(_) => super::visits::control(outer)?,
                Source::Run(_) => super::run_length::control(outer)?,
                _ => outer,
            };
            let bytes = source.borrowed_bytes()?.checked_add(cancel.borrowed_state_bytes() as u64)
                .ok_or_else(capacity_error)?;
            (bytes, super::algebraic::control(outer)?)
        }
        Source::AlgebraicProjection(_) => {
            let bytes = source.borrowed_bytes()?.checked_add(cancel.borrowed_state_bytes() as u64)
                .ok_or_else(capacity_error)?;
            (bytes, super::algebraic_projection::control(outer)?)
        }
        Source::Projection(_) => {
            let bytes = source.borrowed_bytes()?.checked_add(cancel.borrowed_state_bytes() as u64)
                .ok_or_else(capacity_error)?;
            (bytes, super::projection::control(outer)?)
        }
        Source::Contacts(_) => {
            let bytes = source.borrowed_bytes()?.checked_add(cancel.borrowed_state_bytes() as u64)
                .ok_or_else(capacity_error)?;
            // 普通交按曲段目录读取，保留解码视图及其返回值的活动空间。
            let local = size_of::<[Result<crate::PublishedContactCurve<'_>>; 3]>() as u64;
            (bytes, outer.checked_add(local).ok_or_else(capacity_error)?)
        }
        Source::Region(_) | Source::Wire(_) => (borrowed(source)?, outer),
    };
    observe_at(cancel, ErrorStage::ResourceAdmission)?;
    ResourceLedger::new(bytes, control(outer)?, limit, limit)
}

pub(super) fn execute(
    source: Source<'_>, requested: u32, ledger: &ResourceLedger, cancel: CancellationToken<'_>, consolidate_circles: bool,
    before_freeze: impl FnOnce(&mut [u32]), before_commit: impl FnOnce(),
) -> Result<(SharedBuffer<u32>, MeasureCost)> {
    let result = prepare(source, requested, ledger, cancel, consolidate_circles, before_freeze)
        .and_then(|(owner, circle_walks, rounds)| {
            let snapshot = ledger.snapshot();
            let cost = MeasureCost {
                borrowed_bytes: snapshot.borrowed,
                peak_controlled_bytes: snapshot.high_water,
                result_allocation_bytes: owner.allocation_bytes(),
                edge_count: source.edge_count(),
                full_circle_walk_count: circle_walks,
                refinement_rounds: rounds,
            };
            before_commit();
            observe_at(cancel, ErrorStage::Commit)?;
            let words = owner.finish_for_return().map_err(|(error, _)| error)?;
            Ok((words, cost))
        });
    if result.is_err() { ledger.seal()?; }
    result
}

/// 活动区间数量有界。代数投影另按最大单端点的实际节点与本轮幅值暂存。
/// 总宽度尚不足时释放本轮全部证据，再以倍增的附加位数计算。限额或算术容量不足即退出。
fn prepare<'l>(
    source: Source<'_>, requested: u32, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    consolidate_circles: bool, before_freeze: impl FnOnce(&mut [u32]),
) -> Result<(PreparedResult<'l, u32>, usize, u32)> {
    let construction = cancel_at(ErrorStage::CandidateConstruction);
    let mut guard = 64u64;
    let mut rounds = 0u32;
    loop {
        observe_at(cancel, ErrorStage::CandidateConstruction)?;
        rounds += 1;
        let p = u64::from(requested).checked_add(guard).ok_or_else(capacity_error)?;
        let ctx = DyadicContext::new(p, ledger, cancel);
        if let Some(cert) = evaluate(source, requested, &ctx, ledger, consolidate_circles, cancel).map_err(construction)?
            && cert.satisfies(&ctx).map_err(construction)?
        {
            let circles = cert.circle_walks;
            let frozen = freeze(source, requested, ledger, &ctx, cert, cancel, before_freeze)?;
            return Ok((frozen, circles, rounds));
        }
        guard = guard.checked_mul(2).ok_or_else(capacity_error)?;
    }
}

fn freeze<'l>(
    source: Source<'_>, requested: u32, ledger: &'l ResourceLedger, ctx: &DyadicContext<'l, '_>,
    cert: Certificate<'_, 'l>, cancel: CancellationToken<'_>, before_freeze: impl FnOnce(&mut [u32]),
) -> Result<PreparedResult<'l, u32>> {
    let construction = cancel_at(ErrorStage::CandidateConstruction);
    let size = result::encode(&cert, None, cancel).map_err(construction)?;
    let mut owner = BudgetedBuffer::try_allocate(ledger, BufferLayout::for_capacity(size as u64)?)?;
    {
        let mut loan = owner.loan();
        loan.fill_to(size, 0, cancel).map_err(construction)?;
        let words = loan.as_mut_slice();
        require(result::encode(&cert, Some(words), cancel).map_err(construction)? == size)?;
        before_freeze(words);
    }
    let frozen = owner.freeze(size).map_err(|(error, _)| error)?;
    result::check(frozen.as_slice(), source, requested, &cert, ctx, cancel)
        .map_err(cancel_at(ErrorStage::CandidateValidation))?;
    drop(cert);
    frozen.try_prepare_shared().map_err(|(error, _)| error)
}

pub(super) fn borrowed(source: Source<'_>) -> Result<u64> {
    source.borrowed_bytes()?.checked_add(size_of::<CancellationState>() as u64).ok_or_else(capacity_error)
}

pub(super) fn control(outer: u64) -> Result<u64> {
    // 源解码、单边积分、整圆识别和实际冻结核验是本入口的最长活动路径。
    // 局部聚合量及整数内联存储在固定控制中，较宽幅值由数值层逐个实际申请。
    let local = size_of::<(
        [ResourceLedger; 2], [Source<'_>; 10], [PublishedRegionEdge<'_>; 6], [PublishedRegionWalk<'_>; 4],
        [FragmentInputLimbs<'_>; 8], [RationalInputLimbs<'_>; 20], [DyadicInterval<'_>; 48],
        [Certificate<'_, '_>; 6], [Writer<'_, '_>; 5], [Record<'_>; 5], [MeasureInterval<'_>; 14],
        [BudgetedBuffer<'_, u32, Building>; 4], [BudgetedBuffer<'_, u32, Frozen>; 4],
        [PreparedResult<'_, u32>; 4], [MeasureCost; 6], [Result<()>; 20], [CancellationToken<'_>; 20],
        [usize; 48], [u64; 40],
    )>() as u64;
    let numeric = dyadic_control_bytes().ok_or_else(capacity_error)?;
    [local, numeric, outer, shared_result_control_cost::<u32>()?]
        .into_iter().try_fold(0u64, |a, b| a.checked_add(b).ok_or_else(capacity_error))
}
