//! 单个已发布区域的真实开面与闭材料分量。这里的排列只允许真边界。
mod assemble;
mod skeleton;
mod verify;
#[cfg(test)]
pub(in crate::algebraic::general) mod tests;

use super::{components::{group_atoms,in_box}, coverage::Coverage, germ::Germ, ray};
use crate::algebraic::general::{
    buffer::{Buffer,filled}, events::{Arrangement,visit_closed_bounds}, generate::Fragments,
    geometry::{Geometry,Point},
};
use crate::error::{cancel_at,capacity_error,observe,rejected,require};
use core::{cmp::Ordering,mem::size_of};
use cosmos_foundation::{CancellationToken,ErrorStage,Result};
use cosmos_memory::BufferLayout;
use cosmos_runtime::{BudgetedBuffer,BudgetedScratch,PreparedResult,ResourceLedger};

/// 仅供本次同账使用，按最左点的字典序排列。顶点和原子归属须另行核对。
struct Groups<'l> {
    owners: BudgetedScratch<'l,usize>,
    boxes: Buffer<'l,[Point;2]>,
    anchors: Buffer<'l,usize>,
    outer: Buffer<'l,usize>,
    offsets: BudgetedScratch<'l,usize>,
    ids: BudgetedScratch<'l,usize>,
}

impl Groups<'_> {
    fn edges(&self,group:usize) -> &[usize] {
        let b = self.offsets.as_slice();
        &self.ids.as_slice()[b[group]..b[group+1]]
    }
}

pub(in crate::algebraic::general) fn control() -> u64 {
    size_of::<(
        [Groups<'_>; 3], [BudgetedScratch<'_,usize>; 24], [BudgetedScratch<'_,i64>; 5],
        [BudgetedScratch<'_,bool>; 6], [BudgetedScratch<'_,[usize;3]>; 6],
        [BudgetedScratch<'_,Option<(bool,usize)>>; 5], [BudgetedScratch<'_,(bool,usize)>; 3],
        [Buffer<'_,usize>; 6],
        [Buffer<'_,[Point;2]>; 4], [BufferLayout<u32>; 4],
        [Result<PreparedResult<'_,u32>>; 5], [Point; 42], [Germ; 6],
        [[usize;3]; 24], [usize; 168], [i64; 16], [u32; 28], [CancellationToken<'_>; 14],
    )>() as u64
}

/// @pre 只含单份已发布材料的全部原边。实际环序、每次经过和绝对覆盖已经核验。
/// @post 逐原边冻结三列紧排局部编号。最终核对使用实际冻结载荷。
/// @complexity 线性暂存，时间另计索引、相交盒间的目标边访问及精确计算。
pub(in crate::algebraic::general) fn prepare<'l>(
    g: &mut Geometry<'_, '_>, f: &Fragments<'_>, a: &Arrangement<'_>, c: &Coverage<'_,2>,
    ledger: &'l ResourceLedger,
) -> Result<([usize;3],PreparedResult<'l,u32>)> {
    let cancel = g.eval.cancel;
    let construct = cancel_at(ErrorStage::CandidateConstruction);
    let validate = cancel_at(ErrorStage::CandidateValidation);
    require(a.atoms.len() != 0 && a.atoms.len() == a.occurrences.len())?;
    let groups = skeleton::collect(g,f,a,c,ledger).map_err(construct)?;
    let (rows,counts) = assemble::build(g,f,a,c,&groups,ledger).map_err(construct)?;
    let len = rows.as_slice().len().checked_mul(3).ok_or_else(capacity_error)?;
    let mut output = BudgetedBuffer::try_allocate(ledger,BufferLayout::for_capacity(len as u64)?)?;
    let mut loan = output.loan();
    for row in rows.as_slice() {
        observe(cancel).map_err(construct)?;
        for &value in row {
            loan.append(u32::try_from(value).map_err(|_| capacity_error())?)?;
        }
    }
    drop(rows);
    let frozen = output.freeze(len).map_err(|(e,_)| e)?;
    verify::check(g,f,a,c,&groups,counts,frozen.as_slice(),ledger).map_err(validate)?;
    Ok((counts,frozen.try_prepare_shared().map_err(|(e,_)| e)?))
}
