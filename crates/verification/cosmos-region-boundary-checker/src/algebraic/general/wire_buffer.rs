//! 旧线弧支撑的闭圆盘正缓冲。生产和检查共享已证明的矩形、扇区和端盘几何。
mod draft;
mod round;
pub use round::publish_round_union;
pub use round::{boolean_round_batches, intersect_round_batches_ordinary};
pub use round::{PublishedRoundIntersectionTrace, RoundIntersectionCurve, RoundIntersectionPoint, trace_round_batches_intersection};
pub use round::{PublishedRoundUnionTrace, RoundBoundarySpan, trace_published_round_union};
pub use round::{PublishedRoundBooleanTrace, RoundBooleanSpan, RoundBoundarySources, trace_round_batches_boolean};
mod verify;
#[cfg(test)]
mod tests;

use super::{PublishedAlgebraicRegion,WORKING_SET_LIMIT,controls,geometry::Geometry,numbers::Value,prepare_positive_blocks};
use cosmos_support_checker::PublishedSupport;
use crate::error::{cancel_at,capacity_error,observe_at,require};
use cosmos_foundation::{CancellationState,CancellationToken,ErrorStage,Result};
use cosmos_runtime::{ResourceLedger,resource_entry_control_cost};
use core::mem::size_of;

/// @brief 发布线网与闭圆盘的二维正则和。twice_radius 为以 nm 计的两倍半径。
/// @pre source 属于已签发的旧有理载体线弧支撑，twice_radius 至多两倍 u32::MAX。
/// @post 正半径保留解析边界；零半径无二维材料。结果独立于原线网。
/// @complexity E 条规范边与 V 个必要点产生 O(E+V) 块片。只建立一次共同排列，
/// 按闭盒候选、真实事件、分量探测及数值位长计量。
pub fn buffer_published_wire(
    source:&PublishedSupport,twice_radius:u64,cancel:CancellationToken<'_>,outer:u64,
) -> Result<PublishedAlgebraicRegion> {
    observe_at(cancel,ErrorStage::InputValidation)?;
    require(twice_radius<=2*u64::from(u32::MAX))?;
    if twice_radius==0 || source.edge_count()==0 {
        let ledger=ResourceLedger::new(empty_borrowed(),empty_control(outer)?,WORKING_SET_LIMIT,WORKING_SET_LIMIT)?;
        return execute_empty(cancel,&ledger,||{});
    }
    let borrowed=source.borrowed_bytes()?.checked_add(size_of::<CancellationState>() as u64).ok_or_else(capacity_error)?;
    let fixed=fixed_control(outer)?;
    let ledger=ResourceLedger::new(borrowed,fixed,WORKING_SET_LIMIT,WORKING_SET_LIMIT)?;
    execute(source,twice_radius,cancel,&ledger,||{})
}

fn execute_empty(
    cancel:CancellationToken<'_>,ledger:&ResourceLedger,before_commit:impl FnOnce(),
) -> Result<PublishedAlgebraicRegion> {
    before_commit();
    let ready=observe_at(cancel,ErrorStage::Commit);
    // 空代数结果内联。没有待提交的共享块，失败和成功都只需封账。
    ledger.seal()?;
    ready?;
    Ok(PublishedAlgebraicRegion::empty())
}

// 零半径或空支撑只借用对象头部及取消信号。
fn empty_borrowed()->u64 {size_of::<PublishedSupport>() as u64+size_of::<CancellationState>() as u64}

fn empty_control(outer:u64)->Result<u64> {
    let local=size_of::<(
        [&PublishedSupport;3],[CancellationToken<'_>;4],[Result<PublishedAlgebraicRegion>;4],
        [ResourceLedger;2],[Result<ResourceLedger>;2],[u64;5],
    )>() as u64;
    resource_entry_control_cost::<u32>()?.checked_add(local)
        .and_then(|n|n.checked_add(outer)).ok_or_else(capacity_error)
}

fn execute(
    source:&PublishedSupport,twice_radius:u64,cancel:CancellationToken<'_>,ledger:&ResourceLedger,before_commit:impl FnOnce(),
) -> Result<PublishedAlgebraicRegion> {
    let result=prepare(source,twice_radius,cancel,ledger).and_then(|prepared| {
        before_commit();
        observe_at(cancel,ErrorStage::Commit)?;
        prepared.finish_for_return().map(PublishedAlgebraicRegion::from_general).map_err(|(error,_)|error)
    });
    if result.is_err() {ledger.seal()?;}
    result
}

fn prepare<'l>(
    source:&PublishedSupport,twice_radius:u64,cancel:CancellationToken<'_>,ledger:&'l ResourceLedger,
) -> Result<cosmos_runtime::PreparedResult<'l,u32>> {
    let construct=cancel_at(ErrorStage::CandidateConstruction);
    let mut g=Geometry::new(ledger,cancel).map_err(construct)?;
    let diameter=g.integer(i64::try_from(twice_radius).map_err(|_|capacity_error())?).map_err(construct)?;
    let pair=radius(&mut g,twice_radius,diameter).map_err(construct)?;
    let draft=draft::stage(&mut g,source,pair,ledger).map_err(construct)?;
    verify::check(&mut g,source,twice_radius,pair,&draft,ledger).map_err(cancel_at(ErrorStage::CandidateValidation))?;
    prepare_positive_blocks(&mut g,&draft.blocks,ledger,cancel)
}

fn radius(g:&mut Geometry<'_, '_>,twice_radius:u64,diameter:Value)->Result<[Value;2]> {
    let half=g.integer(i64::try_from(twice_radius/2).map_err(|_|capacity_error())?)?;
    if twice_radius%2==0 {
        let [square]=g.eval.construct_base(&mut g.numbers,[half],12,|w,[r]|Ok([w.mul(r,r)?]))?;
        return Ok([half,square]);
    }
    g.eval.construct_base(&mut g.numbers,[diameter],16,|w,[d]| {
        let two=w.integer(2)?;
        let r=w.div_rational(d,two)?;
        Ok([r,w.mul(r,r)?])
    })
}

fn fixed_control(outer:u64)->Result<u64> {
    controls()?.checked_add(wire_control()).and_then(|n|n.checked_add(outer)).ok_or_else(capacity_error)
}

fn wire_control() -> u64 {
    size_of::<(
        [draft::Draft<'_>;2], [draft::Parent;4], [super::geometry::Point;12],
        [super::generate::Fragment;8], [cosmos_intersection::FragmentInputLimbs<'_>;3],
        [Option<cosmos_numeric::RationalRef<'_,'_>>;4], [cosmos_runtime::BudgetedScratch<'_,u8>;4],
        [CancellationToken<'_>;4],[Result<PublishedAlgebraicRegion>;4],
    )>() as u64
}
