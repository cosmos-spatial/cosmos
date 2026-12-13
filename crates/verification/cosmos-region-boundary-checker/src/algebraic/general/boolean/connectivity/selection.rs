//! 从已核连通查询选面。沿用原材料单侧排列，在真实跳变处重排结果游走。
mod at_points;
mod seeds;
pub use at_points::published_region_at_points;
pub use seeds::RegionSeedSelection;
mod decide;
mod verify;
#[cfg(test)]
mod tests;

use super::*;
pub use super::request::RegionSelection;
use crate::algebraic::general::{
    boolean::prepare_area, buffer::filled, events::Arrangement, generate::Fragments, topology::Coverage,
};
use crate::error::{observe,rejected,require};
use core::mem::size_of_val;
use cosmos_foundation::{Error,ErrorCode};
use cosmos_runtime::BudgetedScratch;
use RegionSelection as Pick;

impl PublishedRegionConnectivity<'_> {
    /// @brief 从本查询的实际原边选择有界开面并取闭包。三列编号限于当前借用。
    /// @pre 只接受内部、闭材料和有界孔的现有编号。重复出现按集合解释。
    /// @post 返回解析、自持区域。空列表填孔保持原集合，空提取返回空区域。
    /// @complexity 单侧排列及真实候选之外，选面和反验按原子、经过、请求和分量线性处理。
    /// @thread_safety 同步只读，取消或容量、预算、核验失败均不改变原查询。
    pub fn select(
        &self, selection:Pick<'_>, cancel:CancellationToken<'_>, outer:u64,
    ) -> Result<PublishedAlgebraicRegion> {
        observe_at(cancel,ErrorStage::InputValidation)?;
        let ledger = budget(self,selection,cancel,outer,WORKING_SET_LIMIT)?;
        execute(self,selection,cancel,&ledger,|| {})
    }
}

impl<'a> RegionSelection<'a> {
    fn ids(self) -> &'a [usize] {
        match self {
            Pick::Interiors(v) | Pick::Closed(v) | Pick::Holes(v) | Pick::FillHoles(v) => v,
            Pick::FillAllHoles => &[],
        }
    }

    fn validate(self, index:&PublishedRegionConnectivity<'_>, cancel:CancellationToken<'_>) -> Result<()> {
        observe_at(cancel,ErrorStage::InputValidation)?;
        for (pos,&id) in self.ids().iter().enumerate() {
            observe_at(cancel,ErrorStage::InputValidation)?;
            let code = match self {
                Pick::Interiors(_) if id<index.interior_count() => continue,
                Pick::Closed(_) if id<index.closed_count() => continue,
                Pick::Holes(_) | Pick::FillHoles(_) if id==0 => ErrorCode::ContractMismatch,
                Pick::Holes(_) | Pick::FillHoles(_) if id<=index.hole_count() => continue,
                _ => ErrorCode::ResultIndexOutOfRange,
            };
            return Err(Error { code,stage:Some(ErrorStage::InputValidation),input_index:Some(pos as u64) });
        }
        Ok(())
    }
}

fn budget(
    index:&PublishedRegionConnectivity<'_>, pick:Pick<'_>, cancel:CancellationToken<'_>, outer:u64, limit:u64,
) -> Result<ResourceLedger> {
    selection_budget(index,size_of_val(pick.ids()) as u64,cancel,outer,limit)
}

// 按号请求借用编号切片。按点请求借用有效点和已核点位，编号列直接在此账申请。
fn selection_budget(
    index:&PublishedRegionConnectivity<'_>, requested:u64, cancel:CancellationToken<'_>, outer:u64, limit:u64,
) -> Result<ResourceLedger> {
    observe_at(cancel,ErrorStage::ResourceAdmission)?;
    let borrowed = [
        size_of_val(index) as u64, index.words.as_ref().map_or(0,SharedBuffer::allocation_bytes),
        requested, cancel.borrowed_state_bytes() as u64,
    ].into_iter().try_fold(Input::borrowed([index.input;2])?,|n,x| n.checked_add(x).ok_or_else(capacity_error))?;
    // 输入覆盖在新覆盖传播和独立反验期间仍然活着。动态表各自在同账申请。
    let extra = size_of::<(
        [Pick<'_>;12], [&PublishedRegionConnectivity<'_>;12], [Input<'_>;8],
        [Coverage<'_,2>;3], [BudgetedScratch<'_,usize>;16], [BudgetedScratch<'_,i64>;4],
        [BudgetedScratch<'_,u8>;5], [BudgetedScratch<'_,bool>;5],
        [PublishedAlgebraicRegion;4], [Result<PublishedAlgebraicRegion>;5],
        [Result<Option<PreparedResult<'_,u32>>>;5], [RegionPieceComponents;8],
        [CancellationToken<'_>;12], [usize;88], [[i64;2];12], [bool;36],
    )>() as u64;
    let fixed = fixed_control(outer)?.checked_add(extra).ok_or_else(capacity_error)?;
    ResourceLedger::new(borrowed,fixed,limit,limit)
}

fn execute(
    index:&PublishedRegionConnectivity<'_>, pick:Pick<'_>, cancel:CancellationToken<'_>,
    ledger:&ResourceLedger, before_commit:impl FnOnce(),
) -> Result<PublishedAlgebraicRegion> {
    finish(prepare(index,pick,cancel,ledger),cancel,ledger,before_commit)
}

/// 所有请求暂存完成实际归还后，才允许把准备好的区域移出同一工作账。
fn finish<'l>(
    ready: Result<Option<PreparedResult<'l,u32>>>, cancel:CancellationToken<'_>,
    ledger:&'l ResourceLedger, before_commit:impl FnOnce(),
) -> Result<PublishedAlgebraicRegion> {
    let result = ready.and_then(|pending| {
        before_commit();
        observe_at(cancel,ErrorStage::Commit)?;
        let Some(pending) = pending else {
            ledger.seal()?;
            return Ok(PublishedAlgebraicRegion::empty());
        };
        let words = pending.finish_for_return().map_err(|(e,_)| e)?;
        Ok(PublishedAlgebraicRegion::from_general(words))
    });
    if result.is_err() { ledger.seal()?; }
    result
}

fn prepare<'l>(
    index:&PublishedRegionConnectivity<'_>, pick:Pick<'_>, cancel:CancellationToken<'_>,
    ledger:&'l ResourceLedger,
) -> Result<Option<PreparedResult<'l,u32>>> {
    pick.validate(index,cancel)?;
    if index.piece_count()==0 { return Ok(None); }
    let construct = cancel_at(ErrorStage::CandidateConstruction);
    let validate = cancel_at(ErrorStage::CandidateValidation);
    let mut g = Geometry::new(ledger,cancel).map_err(construct)?;
    let empty = PublishedAlgebraicRegion::empty();
    let inputs = [index.input,Input::Algebraic(&empty)];
    let (f,split) = source::stage(&mut g,inputs,ledger).map_err(construct)?;
    with_overlay(&mut g,&f,split,inputs,MaterialBooleanOperation::Union,ledger,|g,f,a,old,ledger| {
        require(a.atoms.len()==a.occurrences.len() && f.blocks.len()==index.piece_count())?;
        let new = decide::coverage(g,f,a,index,pick,ledger)?;
        verify::bound(a,f,old,&new,index,pick,ledger,cancel).map_err(validate)?;
        prepare_area(g,f,a,&new,ledger).map_err(construct)
    })
}
