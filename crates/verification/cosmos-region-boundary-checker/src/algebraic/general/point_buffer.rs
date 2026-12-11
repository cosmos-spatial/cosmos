//! P0 规范点集的闭圆盘二维正缓冲，直接交付旧有理圆载体的 Region。
mod draft;
mod number;
mod publish;
mod verify;
#[cfg(test)]
mod tests;

use super::{WORKING_SET_LIMIT,buffer::Buffer};
use crate::{PublishedRegion,error::{cancel_at,capacity_error,observe_at,require},publication,region_boolean};
use cosmos_foundation::{CancellationState,CancellationToken,ErrorStage,Result};
use cosmos_pointset_checker::PointSet;
use cosmos_region_boundary::disk_contacts::MAX_TWICE_RADIUS;
use cosmos_runtime::ResourceLedger;
use core::mem::size_of;

/// @brief 以一次共同排列发布全部等半径闭盘的并。twice_radius 是两倍半径，单位 nm。
/// @pre source 为规范 P0 点集，twice_radius 至多两倍 u32::MAX。
/// @post 普通 Region 持有全部解析边界，圆心和平方半径有理。零半径没有二维材料。
/// @complexity 单点直接冻结定长目录。N 个中心的预处理为 O(N)。共线只送实际暴露弧进旧严格造面；
/// 通用闭盘并按实际闭盒候选、求交事件和选面工作量计量。
pub fn buffer_published_points(
    source:&PointSet,twice_radius:u64,cancel:CancellationToken<'_>,outer:u64,
) -> Result<PublishedRegion> {
    observe_at(cancel,ErrorStage::InputValidation)?;
    require(twice_radius<=MAX_TWICE_RADIUS)?;
    if twice_radius==0 || source.is_empty() {
        let ledger=ResourceLedger::new(empty_borrowed(),empty_control(outer)?,WORKING_SET_LIMIT,WORKING_SET_LIMIT)?;
        return execute_empty(cancel,&ledger,||{});
    }
    let borrowed=source.borrowed_bytes()?.checked_add(size_of::<CancellationState>() as u64).ok_or_else(capacity_error)?;
    let fixed = if source.len() == 1 { singleton_control(outer)? } else { fixed_control(outer)? };
    let ledger=ResourceLedger::new(borrowed,fixed,WORKING_SET_LIMIT,WORKING_SET_LIMIT)?;
    execute(source,twice_radius,cancel,&ledger,||{})
}

fn execute_empty(
    cancel:CancellationToken<'_>,ledger:&ResourceLedger,before_commit:impl FnOnce(),
) -> Result<PublishedRegion> {
    let result=publication::prepare_empty_region(ledger,cancel).map_err(cancel_at(ErrorStage::CandidateConstruction)).and_then(|prepared| {
        before_commit();
        prepared.finish(cancel).map_err(cancel_at(ErrorStage::Commit))
    });
    if result.is_err() {ledger.seal()?;}
    result
}

// 空路径只读取输入对象的头部，既不读也不保活点载荷。
fn empty_borrowed()->u64 {size_of::<PointSet>() as u64+size_of::<CancellationState>() as u64}

fn empty_control(outer:u64)->Result<u64> {
    let local=size_of::<(
        [&PointSet;3],[CancellationToken<'_>;4],[Result<PublishedRegion>;4],
        [ResourceLedger;2],[Result<ResourceLedger>;2],[u64;5],
    )>() as u64;
    publication::empty_region_control_bytes()?.checked_add(local)
        .and_then(|n|n.checked_add(outer)).ok_or_else(capacity_error)
}

fn execute(
    source:&PointSet,twice_radius:u64,cancel:CancellationToken<'_>,ledger:&ResourceLedger,before_commit:impl FnOnce(),
) -> Result<PublishedRegion> {
    let result=prepare(source,twice_radius,cancel,ledger).and_then(|prepared| {
        before_commit();
        prepared.finish(cancel).map_err(cancel_at(ErrorStage::Commit))
    });
    if result.is_err() {ledger.seal()?;}
    result
}

fn prepare<'l>(
    source:&PointSet,twice_radius:u64,cancel:CancellationToken<'_>,ledger:&'l ResourceLedger,
) -> Result<crate::publication::PreparedRegion<'l>> {
    let n=usize::try_from(source.len()).map_err(|_|capacity_error())?;
    let construct=cancel_at(ErrorStage::CandidateConstruction);
    if n == 1 {
        return publication::disk::prepare(source, twice_radius, ledger, cancel, |_| {}).map_err(construct);
    }
    let draft=draft::stage(source,n,twice_radius,ledger,cancel).map_err(construct)?;
    verify::check(source,n,twice_radius,&draft,ledger,cancel).map_err(cancel_at(ErrorStage::CandidateValidation))?;
    publish::prepare(&draft,ledger,cancel).map_err(construct)
}

fn singleton_control(outer: u64) -> Result<u64> {
    publication::disk::control_bytes()?.checked_add(outer).ok_or_else(capacity_error)
}

fn fixed_control(outer:u64)->Result<u64> {
    let local=size_of::<(
        [draft::Draft<'_>;2],[draft::Disk;4],[number::ExactPoint;12],[number::Ratio;12],
        [CancellationToken<'_>;4],[Result<PublishedRegion>;4],[cosmos_runtime::BudgetedScratch<'_,u32>;12],
        [cosmos_intersection::FragmentInputLimbs<'_>;4],[cosmos_intersection::ContourInput<'_,'_,'_>;4],
    )>() as u64;
    region_boolean::geometry_control_bytes()?.checked_add(region_boolean::filling_control_bytes())
        .and_then(|n|n.checked_add(local)).and_then(|n|n.checked_add(outer)).ok_or_else(capacity_error)
}
