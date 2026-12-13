//! 已发布材料的开分量与闭分量。位置表只随本次输入借用，不持有第二份几何。
use super::{Input, Result, CancellationToken};
use cosmos_memory::SharedBuffer;
mod location;
mod locations;
pub use locations::{DiskBoundaryHit, RegionDiskTrace};
pub use locations::{PublishedRegionLocationReport, published_region_location_report};
pub use locations::{PublishedRoundBoundaryReport, published_round_boundary_report};
pub use locations::{RegionRoundSegmentPlacements, RoundSegmentPlacement};
pub use locations::{RegionRoundSegmentTrace, RoundSegmentBoundaryHit};
pub use locations::{DiskBoundaryGap, RegionDiskGaps};
pub use locations::{BoundaryGap, RegionRoundSegmentGaps};
pub use locations::{RegionRoundSupportClearances, RoundSupportBoundaryClearance};
pub use locations::{DiskPlacement, RegionDiskPlacements, RegionComponentLocation, RegionComponentLocations};
mod request;
mod selection;
pub use selection::{RegionSeedSelection, RegionSelection, published_region_at_points};

/// 当前查询中的三个局部编号，不能与其他查询或原区域的分量表直接混用。
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub struct RegionPieceComponents {
    /// 有向边左邻的内部分量，从 0 开始。
    pub interior: usize,
    /// 有向边右邻的补集分量，0 为无界外部，1 起为孔。
    pub complement: usize,
    /// 这条边所在的闭材料分量，从 0 开始。
    pub closed: usize,
}

/// 只能由本次绑定到真实来源的冻结表和其原输入构成。
pub struct PublishedRegionConnectivity<'a> {
    input: Input<'a>,
    counts: [usize;3],
    words: Option<SharedBuffer<u32>>,
}

impl<'a> PublishedRegionConnectivity<'a> {
    pub(super) fn source(&self) -> Input<'a> { self.input }

    /// 仅供同次线面经过报告在所有借用结束后接手已核材料片表。
    pub(super) fn into_piece_table(self) -> Option<SharedBuffer<u32>> { self.words }

    /// 输入几何由调用方单独计入。此处只含目录本体和它实际持有的分配。
    pub(super) fn index_bytes(&self) -> Result<u64> {
        (size_of::<Self>() as u64).checked_add(self.words.as_ref().map_or(0, SharedBuffer::allocation_bytes))
            .ok_or_else(capacity_error)
    }
}

impl PublishedRegionConnectivity<'_> {
    pub fn piece_count(&self) -> usize { self.input.len() }
    pub fn interior_count(&self) -> usize { self.counts[0] }
    pub fn hole_count(&self) -> usize { self.counts[1] }
    pub fn closed_count(&self) -> usize { self.counts[2] }
    pub fn piece(&self,index:usize) -> Option<RegionPieceComponents> {
        piece_at(&self.words, index)
    }
}

/// 借读与自持报告共用同一组三列。片号不经截断，也不重新划分材料。
pub(super) fn piece_at(words: &Option<SharedBuffer<u32>>, index: usize) -> Option<RegionPieceComponents> {
    let at = index.checked_mul(3)?;
    let &[a,b,c,..] = words.as_ref()?.as_slice().get(at..)? else { return None; };
    Some(RegionPieceComponents { interior:a as usize,complement:b as usize,closed:c as usize })
}

use super::{
    Geometry, MaterialBooleanOperation, PreparedResult, PublishedAlgebraicRegion, ResourceLedger,
    WORKING_SET_LIMIT, fixed_control, size_of, source, with_overlay,
};
use crate::algebraic::general::topology::regions;
use crate::error::{cancel_at, capacity_error, observe_at};
use cosmos_foundation::ErrorStage;

#[cfg(test)]
mod tests;

/// @brief 对单份已发布材料按本身的有向边查询内外及闭集连通性。
/// @pre 输入为已核验、内部在左的完整规范边界。outer 含调用方固定控制。
/// @post 至多一份三列目录。空集合法，仅有无界补集。失败与取消均无部分交付。
/// @complexity 单侧排列外按骨架盒候选、实际射线经过和精确位长计费。深嵌套可为二次。
/// @thread_safety 同步执行，输入与返回值同寿命，工作账在返回时关闭。
pub fn published_region_connectivity<'a>(
    input: Input<'a>, cancel: CancellationToken<'_>, outer:u64,
) -> Result<PublishedRegionConnectivity<'a>> {
    observe_at(cancel,ErrorStage::InputValidation)?;
    let ledger = budget(input,cancel,outer,WORKING_SET_LIMIT)?;
    execute(input,cancel,&ledger,|| {})
}

type Ready<'l> = ([usize;3], PreparedResult<'l,u32>);

fn budget(input: Input<'_>, cancel: CancellationToken<'_>, outer:u64, limit:u64) -> Result<ResourceLedger> {
    observe_at(cancel,ErrorStage::ResourceAdmission)?;
    let borrowed = Input::borrowed([input;2])?.checked_add(cancel.borrowed_state_bytes() as u64)
        .ok_or_else(capacity_error)?;
    let extra = size_of::<(
        [Input<'_>; 12], [PublishedAlgebraicRegion; 2], [CancellationToken<'_>; 8],
        [Result<PublishedRegionConnectivity<'_>>; 5], [Result<Option<Ready<'_>>>; 6],
        [Result<ResourceLedger>; 2], [ResourceLedger; 2], [usize; 40], [u64; 12],
    )>() as u64;
    let fixed = fixed_control(outer)?.checked_add(extra)
        .and_then(|n| n.checked_add(regions::control())).ok_or_else(capacity_error)?;
    ResourceLedger::new(borrowed,fixed,limit,limit)
}

fn execute<'a>(
    input: Input<'a>, cancel: CancellationToken<'_>, ledger:&ResourceLedger, before_commit: impl FnOnce(),
) -> Result<PublishedRegionConnectivity<'a>> {
    let result = prepare(input,cancel,ledger).and_then(|pending| {
        before_commit();
        observe_at(cancel,ErrorStage::Commit)?;
        let Some((counts,pending)) = pending else {
            ledger.seal()?;
            return Ok(PublishedRegionConnectivity { input,counts:[0;3],words:None });
        };
        let words = pending.finish_for_return().map_err(|(e,_)| e)?;
        Ok(PublishedRegionConnectivity { input,counts,words:Some(words) })
    });
    if result.is_err() { ledger.seal()?; }
    result
}

fn prepare<'l>(
    input: Input<'_>, cancel: CancellationToken<'_>, ledger:&'l ResourceLedger,
) -> Result<Option<Ready<'l>>> {
    if input.len()==0 { return Ok(None); }
    let construct = cancel_at(ErrorStage::CandidateConstruction);
    let mut g = Geometry::new(ledger,cancel).map_err(construct)?;
    let empty = PublishedAlgebraicRegion::empty();
    let inputs = [input,Input::Algebraic(&empty)];
    let (f,split) = source::stage(&mut g,inputs,ledger).map_err(construct)?;
    with_overlay(&mut g,&f,split,inputs,MaterialBooleanOperation::Union,ledger,
        |g,f,a,c,ledger| regions::prepare(g,f,a,c,ledger).map(Some))
}
