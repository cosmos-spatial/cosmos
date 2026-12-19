//! 已发布区域的一次精确排列与派生查询。
pub(super) mod batch;
pub use batch::{RegionCoverage, evaluate_published_mixed_chain, published_region_coverage};
pub use batch::{
    PublishedMixedChainTrace, RegionChainSide, RegionChainSource, RegionChainSpan, RegionChainWrite,
    trace_published_mixed_chain,
};
pub use batch::{PublishedRegionCoverageTrace, RegionCoverageSource, RegionCoverageSpan, trace_published_region_coverage};
mod boundary_contacts;
pub use boundary_contacts::{intersect_published_boundaries, intersect_wire_published_boundary};
mod compact;
mod connectivity;
pub use connectivity::{RegionSeedSelection, published_region_at_points};
pub use connectivity::{PublishedRegionConnectivity, RegionPieceComponents, RegionSelection, published_region_connectivity};
pub use connectivity::{DiskBoundaryHit, RegionDiskTrace};
pub use connectivity::{RegionRoundSegmentPlacements, RoundSegmentPlacement};
pub use connectivity::{RegionRoundSegmentTrace, RoundSegmentBoundaryHit};
pub use connectivity::{DiskBoundaryGap, RegionDiskGaps};
pub use connectivity::{BoundaryGap, RegionRoundSegmentGaps};
pub use connectivity::{RegionRoundSupportClearances, RoundSupportBoundaryClearance};
pub use connectivity::{DiskPlacement, RegionDiskPlacements, RegionComponentLocation, RegionComponentLocations};
pub use connectivity::{PublishedRegionLocationReport, published_region_location_report};
pub use connectivity::{PublishedRoundBoundaryReport, published_round_boundary_report};
mod input;
pub(super) mod ordinary;
pub(super) mod relation;
mod wire;
pub use wire::{clip_wire_algebraic, intersect_wire_algebraic_ordinary};

pub use wire::{PublishedWirePartition, WireBoundaryMatch, WireRegionSpan, partition_wire_by_region};
pub use wire::{PublishedWireComponentPartition, WireComponentSpan, partition_wire_components};
pub use wire::{PublishedWireSourcePartition, WireSourceSpan, trace_wire_sources};
pub use wire::{PublishedWireSourceOrder, WireSourceVisit, WireVisitBoundary};
pub use wire::{PublishedWireVisitReport, published_wire_visits};
pub use input::Input as PublishedRegionRef;
pub use relation::{RegionRelation, relate_published_regions};
pub use ordinary::intersect_ordinary_algebraic;
pub(super) mod source;

#[cfg(test)]
mod tests;

pub use input::AlgebraicOperands;

use super::{
    PublishedAlgebraicRegion,WORKING_SET_LIMIT,buffer::Buffer,check,controls,events::Arrangement,
    geometry::Geometry,packing,topology::{Boundary,Coverage,Runs},
};
use crate::error::{capacity_error,observe,require};
use cosmos_foundation::{CancellationState,CancellationToken,Result};
use cosmos_intersection::MaterialBooleanOperation;
use cosmos_runtime::{BudgetedScratch,PreparedResult,ResourceLedger};
use core::mem::size_of;
use input::Input;
pub(super) use input::Input as MetricInput;
pub(super) use source::read as read_metric_edge;
pub(super) use compact::point as read_compact_point;
pub(super) use compact::scalar as read_compact_scalar;

/// @brief 两份已发布材料的四种二维正则布尔，至少一侧为代数区域。
/// @post 独立核对两侧材料和真实扇区，返回自持解析边界。结果可作下一次同域输入。
/// @complexity N 为细分后的原片数，K 为候选数。一次共同排列，来源和开面各保留两侧的
/// 实际净贡献和覆盖。各阶段另按实际代数分量位长及跨分量探测计量。
/// @thread_safety 输入仅在调用内只读，输出独立持有。全部动态存储同账申请和释放，
/// 最终取消发生在暂存归还后。
pub fn boolean_algebraic_regions(
    inputs:AlgebraicOperands<'_>,op:MaterialBooleanOperation,cancel:CancellationToken<'_>,outer:u64,
) -> Result<PublishedAlgebraicRegion> {
    observe(cancel)?;
    let inputs=inputs.inputs();
    let borrowed=Input::borrowed(inputs)?.checked_add(size_of::<CancellationState>() as u64).ok_or_else(capacity_error)?;
    let fixed=fixed_control(outer)?;
    let ledger=ResourceLedger::new(borrowed,fixed,WORKING_SET_LIMIT,WORKING_SET_LIMIT)?;
    execute(inputs,op,cancel,&ledger,||{})
}

fn execute(
    inputs:[Input<'_>;2],op:MaterialBooleanOperation,cancel:CancellationToken<'_>,
    ledger:&ResourceLedger,before_commit:impl FnOnce(),
) -> Result<PublishedAlgebraicRegion> {
    let result=prepare(inputs,op,cancel,ledger).and_then(|prepared| {
        before_commit();
        observe(cancel)?;
        let Some(prepared)=prepared else {
            ledger.seal()?;
            return Ok(PublishedAlgebraicRegion::empty());
        };
        prepared.finish_for_return().map(PublishedAlgebraicRegion::from_general).map_err(|(error,_)|error)
    });
    if result.is_err() {ledger.seal()?;}
    result
}

fn prepare<'l>(
    inputs:[Input<'_>;2],op:MaterialBooleanOperation,cancel:CancellationToken<'_>,ledger:&'l ResourceLedger,
) -> Result<Option<PreparedResult<'l,u32>>> {
    let mut g=Geometry::new(ledger,cancel)?;
    let (fragments,split)=source::stage(&mut g,inputs,ledger)?;
    prepare_staged(&mut g,&fragments,split,inputs,op,ledger)
}

fn prepare_staged<'l>(
    g:&mut Geometry<'l, '_>,fragments:&super::generate::Fragments<'l>,split:usize,inputs:[Input<'_>;2],
    op:MaterialBooleanOperation,ledger:&'l ResourceLedger,
) -> Result<Option<PreparedResult<'l,u32>>> {
    with_overlay(g,fragments,split,inputs,op,ledger,prepare_area)
}

/// 布尔、分维普通交和位置关系只读取本次已绑定的同一排列和两侧覆盖。
fn with_overlay<'l, T>(
    g: &mut Geometry<'l, '_>, fragments: &super::generate::Fragments<'l>, split: usize,
    inputs: [Input<'_>; 2], op: MaterialBooleanOperation, ledger: &'l ResourceLedger,
    consume: impl FnOnce(&mut Geometry<'l, '_>, &super::generate::Fragments<'l>,
        &Arrangement<'l>, &Coverage<'l, 2>, &'l ResourceLedger) -> Result<T>,
) -> Result<T> {
    use crate::error::cancel_at;
    use cosmos_foundation::ErrorStage;
    let construct = cancel_at(ErrorStage::CandidateConstruction);
    let validate = cancel_at(ErrorStage::CandidateValidation);
    source::verify(g,fragments,split,inputs).map_err(validate)?;
    let arrangement=Arrangement::construct_published(g,fragments,split,ledger).map_err(construct)?;
    let coverage = pair_coverage(g, fragments, &arrangement, split, [1,1], op, ledger)?;
    consume(g, fragments, &arrangement, &coverage, ledger)
}

/// @pre 输入块已经与各原片和左右切口绑定。规范边界的绕数上界为一，正向块族按侧计数。
/// @post 验证实际原子、环序、分量绝对锚和选择表。返回的每个开扇区含两侧完整覆盖数。
pub(super) fn pair_coverage<'l>(
    g: &mut Geometry<'l, '_>, fragments: &super::generate::Fragments<'l>, arrangement: &Arrangement<'l>,
    split: usize, limits: [i64; 2], op: MaterialBooleanOperation, ledger: &'l ResourceLedger,
) -> Result<Coverage<'l, 2>> {
    use crate::error::cancel_at;
    use cosmos_foundation::ErrorStage;
    let construct = cancel_at(ErrorStage::CandidateConstruction);
    let validate = cancel_at(ErrorStage::CandidateValidation);
    let deltas=check::embedding_pair(g,fragments,arrangement,split,ledger).map_err(validate)?;
    let coverage=Coverage::build_with(g,fragments,arrangement,ledger,selection(op),
        |i|deltas.as_slice()[i]).map_err(construct)?;
    coverage.verify_with(g,arrangement,fragments,ledger,|inside|holds(op,inside),limits,
        |i|deltas.as_slice()[i]).map_err(validate)?;
    drop(deltas);
    Ok(coverage)
}

pub(super) fn prepare_area<'l>(
    g: &mut Geometry<'l, '_>, fragments: &super::generate::Fragments<'l>,
    arrangement: &Arrangement<'l>, coverage: &Coverage<'l, 2>, ledger: &'l ResourceLedger,
) -> Result<Option<PreparedResult<'l, u32>>> {
    with_area(g,fragments,arrangement,coverage,ledger,|_,_,_,ready| Ok(ready))
}

/// 只有成品的真实规范边已核验时，才向附加消费者开放对应游程。空面积仍逐半边核验。
pub(super) fn with_area<'l,T>(
    g: &mut Geometry<'l, '_>, fragments: &super::generate::Fragments<'l>,
    arrangement: &Arrangement<'l>, coverage: &Coverage<'l, 2>, ledger: &'l ResourceLedger,
    consume: impl FnOnce(&Geometry<'l,'_>, &Boundary<'l>, &Runs<'l>, PreparedResult<'l,u32>) -> Result<T>,
) -> Result<Option<T>> {
    let cancel = g.eval.cancel;
    let boundary=Boundary::extract(arrangement,coverage,ledger,cancel)?;
    if boundary.edges.len()==0 {
        // 没有冻结载荷可供 Checker 查验时，逐边核对真值没有任何对外跳变。
        let halves=arrangement.atoms.len().checked_mul(2).ok_or_else(capacity_error)?;
        for half in 0..halves {
            crate::error::observe_at(cancel, cosmos_foundation::ErrorStage::CandidateValidation)?;
            require(!coverage.selects(half))?;
        }
        return Ok(None);
    }
    let runs=Runs::coalesce(g,fragments,arrangement,coverage,&boundary,ledger)?;
    let ready = packing::prepare(g,fragments,arrangement,coverage,&boundary,&runs,ledger)?;
    consume(g,&boundary,&runs,ready).map(Some)
}

fn selection(op:MaterialBooleanOperation)->u8 {
    // 掩码从低到高对应外外、左内、右内、双内。有序差只取左内。
    match op {
        MaterialBooleanOperation::Union=>0b1110,
        MaterialBooleanOperation::Intersection=>0b1000,
        MaterialBooleanOperation::Difference=>0b0010,
        MaterialBooleanOperation::SymmetricDifference=>0b0110,
    }
}

/// 检查器从原运算请求独立解释双方的集合成员资格。
fn holds(op:MaterialBooleanOperation,[left,right]:[bool;2])->bool {
    match op {
        MaterialBooleanOperation::Union=>left||right,
        MaterialBooleanOperation::Intersection=>left&&right,
        MaterialBooleanOperation::Difference=>left&&!right,
        MaterialBooleanOperation::SymmetricDifference=>left!=right,
    }
}

fn fixed_control(outer:u64)->Result<u64> {
    let extra=size_of::<(
        [[Input<'_>;2];4], [Coverage<'_,2>;2], [Buffer<'_,[i64;2]>;4],
        [BudgetedScratch<'_,[i64;2]>;8], [Option<PreparedResult<'_,u32>>;4],
        [super::packing::ExactEdge<'_>;4], [MaterialBooleanOperation;4],
        [super::geometry::SourceEdge;4],[cosmos_intersection::FragmentInputLimbs<'_>;2],
        [Option<cosmos_numeric::RationalRef<'_,'_>>;4], [[u32;4];8],
    )>() as u64;
    controls()?.checked_add(extra).and_then(|n|n.checked_add(outer)).ok_or_else(capacity_error)
}
