//! 已发布代数边界作为同一次精确排列的两个有序操作数。
mod compact;
mod input;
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
    source::verify(g,fragments,split,inputs)?;
    let cancel=g.eval.cancel;
    let arrangement=Arrangement::construct_published(g,fragments,split,ledger)?;
    let deltas=check::embedding_pair(g,fragments,&arrangement,split,ledger)?;
    let coverage=Coverage::build_with(g,fragments,&arrangement,ledger,selection(op),
        |i|deltas.as_slice()[i])?;
    coverage.verify_with(g,&arrangement,fragments,ledger,|inside|holds(op,inside),[1,1],
        |i|deltas.as_slice()[i])?;
    drop(deltas);
    let boundary=Boundary::extract(&arrangement,&coverage,ledger,cancel)?;
    if boundary.edges.len()==0 {
        // 没有冻结载荷可供 Checker 查验时，逐边核对真值没有任何对外跳变。
        let halves=arrangement.atoms.len().checked_mul(2).ok_or_else(capacity_error)?;
        for half in 0..halves {
            observe(cancel)?;
            require(!coverage.selects(half))?;
        }
        return Ok(None);
    }
    let runs=Runs::coalesce(g,fragments,&arrangement,&coverage,&boundary,ledger)?;
    packing::prepare(g,fragments,&arrangement,&coverage,&boundary,&runs,ledger).map(Some)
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
