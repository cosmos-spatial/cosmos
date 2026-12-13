//! 已发布支撑与代数闭材料的裁剪。线网参与细分，在二维覆盖中始终取零权。
mod mode;
mod strata;
mod partition;
pub use partition::{PublishedWireComponentPartition, WireComponentSpan, partition_wire_components};
pub use partition::{PublishedWireSourcePartition, WireSourceSpan, trace_wire_sources};
pub use partition::{PublishedWireSourceOrder, WireSourceVisit, WireVisitBoundary};
pub use partition::{PublishedWireVisitReport, published_wire_visits};
pub use partition::{PublishedWirePartition, WireBoundaryMatch, WireRegionSpan, partition_wire_by_region};
#[cfg(test)]
mod tests;

use mode::Mode;
use super::{Geometry,Input,PublishedAlgebraicRegion,WORKING_SET_LIMIT,ordinary,source};
use crate::algebraic::general::{
    buffer::filled, check, erosion::{self,Pending,PublishedErosion,PublishedErosionCurves},
    events::Arrangement, generate::Fragments, geometry::SourceEdge, topology::Coverage,
};
use crate::error::{cancel_at,capacity_error,observe,observe_at,require};
use core::mem::size_of;
use cosmos_foundation::{CancellationToken,ErrorStage,Result};
use cosmos_runtime::{BudgetedScratch,ResourceLedger};
use cosmos_support_checker::PublishedSupport;

/// @brief 从精确支撑取闭材料覆盖或外部的正长曲段闭包。outside=true 取差。
/// @pre 两份已发布对象在同一坐标系内。空材料与空支撑合法。
/// @post 保留全部解析切口。边界共段只进入交，纯点不作为正则交。
/// @complexity 一次排列，按闭盒候选、真实事件、骨架射线及精确位长计量。
/// @thread_safety 只读至调用结束。失败、容量不足或取消不交付部分结果。
pub fn clip_wire_algebraic(
    wire:&PublishedSupport,region:&PublishedAlgebraicRegion,outside:bool,
    cancel:CancellationToken<'_>,outer:u64,
) -> Result<PublishedErosionCurves> {
    let mode = if outside { Mode::Difference } else { Mode::Intersection };
    evaluate(wire,region,mode,cancel,outer).map(|r|r.curves)
}

/// 同一输入域的普通交。只另列不在任何交曲段闭包上的公共点，面积恒空。
pub fn intersect_wire_algebraic_ordinary(
    wire:&PublishedSupport,region:&PublishedAlgebraicRegion,cancel:CancellationToken<'_>,outer:u64,
) -> Result<PublishedErosion> {
    evaluate(wire,region,Mode::Ordinary,cancel,outer)
}

fn evaluate(
    wire:&PublishedSupport,region:&PublishedAlgebraicRegion,mode:Mode,cancel:CancellationToken<'_>,outer:u64,
) -> Result<PublishedErosion> {
    observe_at(cancel,ErrorStage::InputValidation)?;
    let ledger = budget(wire,region,cancel,outer,WORKING_SET_LIMIT)?;
    execute(wire,region,mode,cancel,&ledger,|| {})
}

fn budget(
    wire:&PublishedSupport,region:&PublishedAlgebraicRegion,cancel:CancellationToken<'_>,outer:u64,limit:u64,
) -> Result<ResourceLedger> {
    admit(wire,Input::Algebraic(region),cancel,outer,limit,0)
}

fn admit(
    wire:&PublishedSupport,region:Input<'_>,cancel:CancellationToken<'_>,outer:u64,limit:u64,index_bytes:u64,
) -> Result<ResourceLedger> {
    observe_at(cancel,ErrorStage::ResourceAdmission)?;
    let borrowed = wire.borrowed_bytes()?.checked_add(region.borrowed_bytes()?)
        .and_then(|n|n.checked_add(index_bytes))
        .and_then(|n|n.checked_add(cancel.borrowed_state_bytes() as u64)).ok_or_else(capacity_error)?;
    let extra = size_of::<(
        [&PublishedSupport;10], [&PublishedAlgebraicRegion;10], [SourceEdge;5], [Result<Mixed<'_>>;2],
        [Option<source::intervals::Directory<'_>>; 4], [Mode;8], [Result<Pending<'_>>;4], [Coverage<'_>;2], [Result<PublishedErosion>;4],
        [BudgetedScratch<'_,[i64;2]>;3], [BudgetedScratch<'_,u8>;5],
        [BudgetedScratch<'_,bool>;4], [CancellationToken<'_>;8], [usize;88], [i64;20],
    )>() as u64;
    let fixed = ordinary::control(outer)?.checked_add(extra).ok_or_else(capacity_error)?;
    ResourceLedger::new(borrowed,fixed,limit,limit)
}

fn execute(
    wire:&PublishedSupport,region:&PublishedAlgebraicRegion,mode:Mode,cancel:CancellationToken<'_>,
    ledger:&ResourceLedger,before_commit:impl FnOnce(),
) -> Result<PublishedErosion> {
    let result = prepare(wire,region,mode,cancel,ledger).and_then(|pending| {
        before_commit();
        observe_at(cancel,ErrorStage::Commit)?;
        erosion::finish(pending,ledger)
    });
    if result.is_err() { ledger.seal()?; }
    result
}

fn prepare<'l>(
    wire:&PublishedSupport,region:&PublishedAlgebraicRegion,mode:Mode,cancel:CancellationToken<'_>,
    ledger:&'l ResourceLedger,
) -> Result<Pending<'l>> {
    if wire.edge_count()==0 || (region.piece_count()==0 && mode!=Mode::Difference) {
        return Ok([None,None,None]);
    }
    let construct = cancel_at(ErrorStage::CandidateConstruction);
    let validate = cancel_at(ErrorStage::CandidateValidation);
    let mut g = Geometry::new(ledger,cancel).map_err(construct)?;
    let Mixed { f,split,a,deltas,coverage } = arrange(&mut g,wire,Input::Algebraic(region),ledger)?;
    let selected = strata::select(&a,&coverage,deltas.as_slice(),mode,ledger,cancel).map_err(construct)?;
    strata::verify(&a,&coverage,deltas.as_slice(),split,mode,&selected,ledger,cancel).map_err(validate)?;
    let [curves,points] = erosion::freeze_contacts(
        &mut g,&a,&f,selected.curves.as_slice(),selected.points.as_slice(),ledger,
    ).map_err(construct)?;
    Ok([None,curves,points])
}

struct Mixed<'l, const N: usize = 1> {
    f: Fragments<'l>,
    split: usize,
    a: Arrangement<'l>,
    deltas: BudgetedScratch<'l, [i64; 2]>,
    coverage: Coverage<'l, N>,
}

/// 已发布材料占第一列，线集仅贡献支撑切口。裁剪和全线位置查询共用此入口。
fn arrange<'l>(
    g: &mut Geometry<'l, '_>, wire: &PublishedSupport, input: Input<'_>, ledger: &'l ResourceLedger,
) -> Result<Mixed<'l>> {
    arrange_with(g, wire, input, ledger, None, |g, f, a, deltas| {
        let construct = cancel_at(ErrorStage::CandidateConstruction);
        let validate = cancel_at(ErrorStage::CandidateValidation);
        // 只有第一组的材料跳变是要传播的闭有向链。第二组开放线、桥和闭环只作零权细分。
        // 相向共边可能使原子净和为零，故锚、传播和核验都不能读 atom.delta。
        let delta = |i:usize| [deltas[i][0]];
        let coverage = Coverage::build_with(g,f,a,ledger,0b10,delta).map_err(construct)?;
        coverage.verify_with(g,a,f,ledger,|[m]|m,[1],delta).map_err(validate)?;
        Ok(coverage)
    })
}

/// 两类查询共享同一套来源和排列检查。构造覆盖以前不能把材料与线的经过抵消。
fn arrange_with<'l, const N: usize>(
    g: &mut Geometry<'l, '_>, wire: &PublishedSupport, input: Input<'_>, ledger: &'l ResourceLedger,
    intervals: Option<source::intervals::Directory<'_>>,
    build: impl FnOnce(&mut Geometry<'l, '_>, &Fragments<'l>, &Arrangement<'l>, &[[i64; 2]])
        -> Result<Coverage<'l, N>>,
) -> Result<Mixed<'l, N>> {
    let construct = cancel_at(ErrorStage::CandidateConstruction);
    let validate = cancel_at(ErrorStage::CandidateValidation);
    let (f, split) = if let Some(directory) = intervals {
        let (f, split) = source::intervals::stage(g, input, wire, directory, ledger).map_err(construct)?;
        source::intervals::verify(g, &f, split, input, wire, directory.len()).map_err(validate)?;
        (f, split)
    } else {
        let (f, split) = source::stage_wire(g, input, wire, ledger).map_err(construct)?;
        source::verify_wire(g, &f, split, input, wire).map_err(validate)?;
        (f, split)
    };
    let a = Arrangement::construct_published(g,&f,split,ledger).map_err(construct)?;
    let deltas = check::embedding_pair(g,&f,&a,split,ledger).map_err(validate)?;
    let coverage = build(g, &f, &a, deltas.as_slice())?;
    Ok(Mixed { f, split, a, deltas, coverage })
}
