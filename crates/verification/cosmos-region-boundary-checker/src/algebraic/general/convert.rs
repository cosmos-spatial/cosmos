//! 按实际保留载体判定能否回转旧域，再由旧域完整签发重建。
mod carriers;
mod endpoints;
mod strict;

use super::{Packed,buffer::Buffer,controls,evaluate::Evaluator,numbers::{Numbers,Value},WORKING_SET_LIMIT};
use crate::{PublishedRegion,error::{capacity_error,observe,rejected,require},region_boolean::geometry_control_bytes};
use cosmos_foundation::{CancellationState,CancellationToken,Result};
use cosmos_intersection::ArcDirection;
use cosmos_numeric::QuadraticBranch;
use cosmos_runtime::{ResourceLedger,BudgetedScratch};
use core::mem::size_of;

#[derive(Clone,Copy)]
struct Carrier {
    values: [Value;3],
    arc: Option<ArcDirection>,
}
#[derive(Clone,Copy)]
struct Coordinate {
    center: Value,
    radical: Option<(QuadraticBranch,Value)>,
}
type Point = [Coordinate;2];

#[derive(Clone,Copy)]
struct Fragment {
    carrier: Carrier,
    ends: [Point;2],
}

/// @brief 转换真实边界。非有理支撑给出 Ok(None)，分配、容量与取消保留错误。
/// @post 去掉同一载体上的可省略分点；必要点从实际保留的旧域载体重建。
/// 旧域严格造面独立核对闭边界、孔和材料后再交付。
pub(in crate::algebraic) fn convert(
    packed:Packed<'_>,borrowed:u64,outer:u64,cancel:CancellationToken<'_>,
) -> Result<Option<PublishedRegion>> {
    observe(cancel)?;
    let borrowed = borrowed.checked_add(size_of::<CancellationState>() as u64).ok_or_else(capacity_error)?;
    let fixed = controls()?.checked_add(geometry_control_bytes()?)
        .and_then(|n| n.checked_add(outer)).ok_or_else(capacity_error)?;
    let ledger = ResourceLedger::new(borrowed,fixed,WORKING_SET_LIMIT,WORKING_SET_LIMIT)?;
    let result = prepare(packed,&ledger,cancel).and_then(|prepared| {
        observe(cancel)?;
        prepared.map(|prepared| prepared.finish(cancel)).transpose()
    });
    if !matches!(result,Ok(Some(_))) { ledger.seal()?; }
    result
}

fn prepare<'l>(
    packed:Packed<'_>, ledger:&'l ResourceLedger,cancel:CancellationToken<'_>,
) -> Result<Option<crate::publication::PreparedRegion<'l>>> {
    let mut numbers = Numbers::new(ledger)?;
    let mut eval = Evaluator::new(ledger,cancel);
    let mut carriers = BudgetedScratch::try_allocate(ledger,packed.len())?;
    for i in 0..packed.len() {
        observe(cancel)?;
        let Some(carrier) = carriers::rationalize(&mut numbers,&mut eval,packed.edge(i)?)? else {return Ok(None);};
        carriers.push(carrier)?;
    }
    let carriers = carriers.as_slice();
    let mut fragments = Buffer::new(ledger,packed.len())?;
    let mut stops = Buffer::new(ledger,packed.walks)?;
    let mut start = 0;
    while start < packed.len() {
        observe(cancel)?;
        let walk = packed.edge(start)?.walk;
        let mut end = start+1;
        while end<packed.len() && packed.edge(end)?.walk==walk {
            observe(cancel)?;
            end+=1;
        }
        let mut first = None;
        let mut previous = None;
        for i in start..end {
            observe(cancel)?;
            let prior = if i==start {end-1} else {i-1};
            let edge = packed.edge(i)?;
            let Some(point) = endpoints::necessary(&mut numbers,&mut eval,carriers[prior],carriers[i],edge.ends[0])? else {continue;};
            if let Some((begin,carrier)) = previous {
                fragments.push(Fragment {carrier,ends:[begin,point]},cancel)?;
            } else { first=Some(point); }
            previous=Some((point,carriers[i]));
        }
        let (last,carrier) = previous.ok_or_else(rejected)?;
        fragments.push(Fragment {carrier,ends:[last,first.ok_or_else(rejected)?]},cancel)?;
        stops.push(fragments.len(),cancel)?;
        start=end;
    }
    require(stops.len()==packed.walks)?;
    strict::prepare(&numbers,fragments.as_slice(),stops.as_slice(),ledger,cancel).map(Some)
}
