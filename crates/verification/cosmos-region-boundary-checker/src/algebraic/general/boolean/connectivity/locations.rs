//! 点与原边仅在闭盒相遇时逐对判定。远侧完整穿越按坐标秩累计。
mod report;
pub use report::{PublishedRegionLocationReport, published_region_location_report};
pub use report::{PublishedRoundBoundaryReport, published_round_boundary_report};
mod axes;
mod strokes;
mod supports;
mod nearby;
mod nearby_check;
#[cfg(test)]
mod nearby_tests;
pub use nearby::{RegionRoundSupportClearances, RoundSupportBoundaryClearance};
mod row;
use row::Row;
mod stroke_check;
use cosmos_region_boundary::round_segment_clearance::RoundSegment;
mod stroke_placement;
mod stroke_result;
pub use stroke_placement::RoundSegmentPlacement;
pub use stroke_result::{RegionRoundSegmentPlacements, RegionRoundSegmentTrace, RoundSegmentBoundaryHit};
mod disk_placement;
mod disks;
mod disk_check;
mod disk_trace;
mod disk_gap;
mod stroke_gaps;
pub use disk_gap::DiskBoundaryGap as BoundaryGap;
pub use stroke_gaps::RegionRoundSegmentGaps;
mod disk_gaps;
mod gap_check;
mod disk_request;
use disk_request::Query;
pub use disk_gap::DiskBoundaryGap;
pub use disk_gaps::RegionDiskGaps;
mod disk_hits;
mod disk_audit;
pub use disk_trace::{DiskBoundaryHit, RegionDiskTrace};
pub use disk_placement::DiskPlacement;
pub use disks::RegionDiskPlacements;
mod encode;
mod table;
mod tree;
mod verify;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod disk_tests;
#[cfg(test)]
mod disk_trace_tests;
#[cfg(test)]
mod gap_tests;
#[cfg(test)]
mod stroke_tests;
#[cfg(test)]
mod stroke_gap_tests;
#[cfg(test)]
mod support_tests;

use super::*;
use crate::algebraic::general::{
    buffer::{Buffer,filled}, events::bounds, generate::{Fragment,Fragments},
    geometry::Point as ExactPoint, topology::ray,
};
use crate::error::{observe,rejected,require};
use core::{cmp::Ordering,mem::size_of_val};
use cosmos_intersection::try_sort;
use cosmos_memory::BufferLayout;
use cosmos_pointset_checker::Point;
use cosmos_runtime::{BudgetedBuffer,BudgetedScratch};
use axes::Grid;
use table::Table;
use tree::Tree;
pub use super::location::RegionComponentLocation;
use RegionComponentLocation as Location;

/// 结果按输入点原序排列，编号属于所借用的连通查询。
pub struct RegionComponentLocations<'a> {
    _index:&'a PublishedRegionConnectivity<'a>,
    count:usize,
    words:Option<SharedBuffer<u32>>,
}

impl RegionComponentLocations<'_> {
    pub fn len(&self) -> usize { self.count }
    pub fn is_empty(&self) -> bool { self.count==0 }

    /// 后续按点选面时该表仍然存活。查询本体、目录和原材料由选面账分别计入。
    pub(super) fn allocation_bytes(&self) -> u64 {
        self.words.as_ref().map_or(0, SharedBuffer::allocation_bytes)
    }

    /// O(1) 读取归属及命中原边切片，越界返回 None。
    pub fn get(&self,position:usize) -> Option<Location<'_>> {
        location_at(&self.words, self.count, position)
    }
}

/// 空材料不需要点表，已核点数仍限定外部行的有效区间。
fn location_at(words: &Option<SharedBuffer<u32>>, count: usize, position: usize) -> Option<Location<'_>> {
    if position >= count { return None; }
    let Some(words) = words else { return Some(Location::Complement { complement: 0 }); };
    Table::read(count, words.as_slice())?.get(position)
}

impl PublishedRegionConnectivity<'_> {
    /// @brief 同次精确定位全部 P0 查询，保留原序、重复和每条命中的原边。
    /// @pre 已发布输入与本查询目录绑定，outer 包含 SDK 控制。
    /// @post 借用查询，结果不再依赖点切片。空材料时所有点在无界外部。
    /// @complexity N 为点与单调片总数，K 为异组闭盒对。O((N+K) log(N+1))，
    /// 另计精确位长。暂存线性于 N 与实际命中数，闭盒相遇最坏可二次。
    /// @thread_safety 同步只读。容量、预算、取消或核验失败均无部分交付。
    pub fn locate_batch(
        &self, points:&[Point], cancel:CancellationToken<'_>, outer:u64,
    ) -> Result<RegionComponentLocations<'_>> {
        observe_at(cancel,ErrorStage::InputValidation)?;
        let ledger = budget(self,points,cancel,outer,WORKING_SET_LIMIT)?;
        execute(self,points,cancel,&ledger,|| {})
    }
}

fn budget(
    index:&PublishedRegionConnectivity<'_>, points:&[Point], cancel:CancellationToken<'_>, outer:u64, limit:u64,
) -> Result<ResourceLedger> {
    account(index,size_of_val(points) as u64,cancel,outer,limit)
}

/// 三个槽依次持有定位、分类与可选的命中或距离报告。
type Pending<'l> = [Option<PreparedResult<'l,u32>>;3];

/// 单块准备在通用控制中已计。空目标只需分类，共同移交的责任由实际份数决定。
fn joint_control(index:&PublishedRegionConnectivity<'_>,n:usize,third:bool) -> Result<u64> {
    if n==0 || index.piece_count()==0 { return Ok(0); }
    if third { cosmos_runtime::three_shared_results_control_cost::<u32>() }
    else { cosmos_runtime::two_shared_results_control_cost::<u32>() }
}

/// @pre 已核三槽，全部其他暂存已归还，调用者刚完成最终取消检查。
/// @post 整组按原顺序移交或拒绝，失败由原调用者在所有权退回后封账。
fn handover(
    index:&PublishedRegionConnectivity<'_>,n:usize,third:bool,ledger:&ResourceLedger,pending:Pending<'_>,
) -> Result<[Option<SharedBuffer<u32>>;3]> {
    match pending {
        [None,None,None] if n==0 => { ledger.seal()?; Ok([None,None,None]) }
        [None,Some(b),None] if n!=0 && index.piece_count()==0 => {
            Ok([None,Some(b.finish_for_return().map_err(|(e,_)| e)?),None])
        }
        [Some(a),Some(b),None] if !third && n!=0 && index.piece_count()!=0 => {
            let [x,y] = PreparedResult::finish_two_for_return([a,b]).map_err(|(e,_)| e)?;
            Ok([Some(x),Some(y),None])
        }
        [Some(a),Some(b),Some(c)] if third && n!=0 && index.piece_count()!=0 => {
            PreparedResult::finish_three_for_return([a,b,c]).map(|v| v.map(Some)).map_err(|(e,_)| e)
        }
        _ => Err(rejected()),
    }
}

fn account(
    index:&PublishedRegionConnectivity<'_>, query_bytes:u64, cancel:CancellationToken<'_>, outer:u64, limit:u64,
) -> Result<ResourceLedger> {
    observe_at(cancel,ErrorStage::ResourceAdmission)?;
    let borrowed = [
        size_of_val(index) as u64, index.words.as_ref().map_or(0,SharedBuffer::allocation_bytes),
        query_bytes, cancel.borrowed_state_bytes() as u64,
    ].into_iter().try_fold(Input::borrowed([index.input;2])?,|n,x| n.checked_add(x).ok_or_else(capacity_error))?;
    let extra = size_of::<(
        [Grid<'_>;3], [Tree<'_>;4], [Table<'_>;6], [Location<'_>;8], [Fragment;8],
        [Buffer<'_,[usize;2]>;4], [Buffer<'_,u32>;4], [Buffer<'_,[ExactPoint;2]>;4],
        [BudgetedScratch<'_,usize>;18], [BudgetedScratch<'_,i128>;6], [BudgetedScratch<'_,bool>;4],
        [Result<RegionComponentLocations<'_>>;6], [Result<Option<PreparedResult<'_,u32>>>;5],
        [Result<ResourceLedger>;2], [ExactPoint;38], [Point;14], [i128;58], [usize;202],
        [&PublishedRegionConnectivity<'_>;12], [RegionPieceComponents;10], [&[Point];10],
        [CancellationToken<'_>;14], [u32;36],
    )>() as u64;
    let fixed = fixed_control(outer)?.checked_add(extra).ok_or_else(capacity_error)?;
    ResourceLedger::new(borrowed,fixed,limit,limit)
}

fn execute<'a>(
    index:&'a PublishedRegionConnectivity<'a>, points:&[Point], cancel:CancellationToken<'_>,
    ledger:&ResourceLedger, before_commit:impl FnOnce(),
) -> Result<RegionComponentLocations<'a>> {
    let result = prepare(index,points,cancel,ledger).and_then(|pending| {
        before_commit();
        observe_at(cancel,ErrorStage::Commit)?;
        let words = if let Some(ready) = pending {
            Some(ready.finish_for_return().map_err(|(e,_)| e)?)
        } else {
            ledger.seal()?;
            None
        };
        Ok(RegionComponentLocations { _index:index,count:points.len(),words })
    });
    if result.is_err() { ledger.seal()?; }
    result
}

fn prepare<'l>(
    index:&PublishedRegionConnectivity<'_>, points:&[Point], cancel:CancellationToken<'_>,
    ledger:&'l ResourceLedger,
) -> Result<Option<PreparedResult<'l,u32>>> {
    if points.is_empty() || index.piece_count()==0 { return Ok(None); }
    let construct = cancel_at(ErrorStage::CandidateConstruction);
    let validate = cancel_at(ErrorStage::CandidateValidation);
    let mut g = Geometry::new(ledger,cancel).map_err(construct)?;
    let empty = PublishedAlgebraicRegion::empty();
    let inputs = [index.input,Input::Algebraic(&empty)];
    let (f,split) = source::stage(&mut g,inputs,ledger).map_err(construct)?;
    source::verify(&mut g,&f,split,inputs).map_err(validate)?;
    axes::check_support(&mut g,&f).map_err(validate)?;
    Ok(Some(prepare_centers(&mut g,&f,index,points,ledger)?))
}

fn prepare_centers<'l>(
    g:&mut Geometry<'l, '_>, f:&Fragments<'l>, index:&PublishedRegionConnectivity<'_>,
    points:&[Point], ledger:&'l ResourceLedger,
) -> Result<PreparedResult<'l,u32>> {
    let cancel = g.eval.cancel;
    let construct = cancel_at(ErrorStage::CandidateConstruction);
    let validate = cancel_at(ErrorStage::CandidateValidation);
    let grid = Grid::build(g,f,points,ledger).map_err(construct)?;
    grid.check(g,f,points).map_err(validate)?;
    let words = encode::draft(g,f,index,&grid,ledger).map_err(construct)?;
    let len = words.len();
    let mut output = BudgetedBuffer::try_allocate(ledger,BufferLayout::for_capacity(len as u64)?)?;
    let mut loan = output.loan();
    for part in words.as_slice().chunks(256) {
        observe(cancel).map_err(construct)?;
        for &v in part { loan.append(v)?; }
    }
    drop(words);
    let frozen = output.freeze(len).map_err(|(e,_)| e)?;
    verify::check(g,f,index,&grid,frozen.as_slice(),ledger).map_err(validate)?;
    frozen.try_prepare_shared().map_err(|(e,_)| e)
}
