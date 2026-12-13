//! 已发布线弧区域的闭圆盘中心集，支持二维正则或实际分维结果。
mod curves;
mod contacts;
pub(super) use contacts::{freeze_contacts, freeze_selected_curves};

/// 仅接收本次核验并同账移交的曲段表。
pub(super) fn checked_curves(words: Option<SharedBuffer<u32>>) -> PublishedErosionCurves {
    PublishedErosionCurves(words)
}
mod freeze;
pub(super) use freeze::points as prepare_points;

/// 仅供同次调用中已经回读核验并移交的点表使用。
pub(super) fn checked_points(words: Option<SharedBuffer<u32>>) -> PublishedErosionPoints {
    PublishedErosionPoints(words)
}
mod strata;
#[cfg(test)]
mod tests;

use super::{
    PublishedAlgebraicRegion,WORKING_SET_LIMIT,buffer::filled,check,controls,events::Arrangement,
    generate::{BlockKind,Fragments},geometry::Geometry,packing,topology::{Boundary,Coverage,Runs},
};
use crate::{PublishedRegion,error::{cancel_at,capacity_error,observe,observe_at,require}};
use cosmos_foundation::{CancellationState,CancellationToken,ErrorStage,Result};
use cosmos_memory::SharedBuffer;
use cosmos_runtime::{PreparedResult,ResourceLedger,resource_entry_control_cost,three_shared_results_control_cost,two_shared_results_control_cost};
use core::mem::size_of;
pub use freeze::{PublishedErosionCurves,PublishedErosionPoints};

/// 独立签发的普通闭圆盘内缩。三个返回值可分别释放或读取。
pub struct PublishedErosion {
    pub area:PublishedAlgebraicRegion,
    pub curves:PublishedErosionCurves,
    pub points:PublishedErosionPoints,
}

/// @brief 求原区域中容得下整闭圆盘的中心。regular 为真时只保留二维正则面积。
/// @pre 原材料是已发布旧 Region，半径为整纳米。
/// @post 非正面部分可有精确闭曲线或孤点，输出自持并一次终裁。零半径保留原材料。
/// @complexity 建立一次共同的局部精确排列。在原片、真实事件与候选外，普通内缩
/// 按实际禁入块经过核对低维，K 个经过用 O(K log(K+1)) 次索引比较。
/// @thread_safety 调用只读借用来源，并拥有私有账目。最后一次取消先于整份结果移交。
pub fn erode_published_region(
    source:&PublishedRegion,radius:u32,regular:bool,cancel:CancellationToken<'_>,outer:u64,
) -> Result<PublishedErosion> {
    observe_at(cancel,ErrorStage::InputValidation)?;
    let empty=source.edge_count()==0;
    let borrowed=if empty {size_of::<PublishedRegion>() as u64} else {source.borrowed_bytes()?};
    let borrowed=borrowed.checked_add(size_of::<CancellationState>() as u64).ok_or_else(capacity_error)?;
    let fixed=fixed_control(empty,!regular,outer)?;
    let ledger=ResourceLedger::new(borrowed,fixed,WORKING_SET_LIMIT,WORKING_SET_LIMIT)?;
    execute(source,radius,regular,cancel,&ledger,||{},|_|{})
}

pub(super) type Pending<'l>=[Option<PreparedResult<'l,u32>>;3];

fn execute(
    source:&PublishedRegion,radius:u32,regular:bool,cancel:CancellationToken<'_>,ledger:&ResourceLedger,
    before_commit:impl FnOnce(),stage:impl FnMut(&'static str),
) -> Result<PublishedErosion> {
    let result=prepare(source,radius,regular,cancel,ledger,stage).and_then(|pending| {
        before_commit();
        observe_at(cancel,ErrorStage::Commit)?;
        finish(pending,ledger)
    });
    if result.is_err() {ledger.seal()?;}
    result
}

pub(super) fn finish(pending:Pending<'_>,ledger:&ResourceLedger)->Result<PublishedErosion> {
    fn one(a:PreparedResult<'_,u32>)->Result<Option<SharedBuffer<u32>>> {
        a.finish_for_return().map(Some).map_err(|(error,_)|error)
    }
    fn two(a:PreparedResult<'_,u32>,b:PreparedResult<'_,u32>)->Result<[Option<SharedBuffer<u32>>;2]> {
        PreparedResult::finish_two_for_return([a,b]).map(|out|out.map(Some)).map_err(|(error,_)|error)
    }
    let [area,curves,points]=match pending {
        [None,None,None]=>{ledger.seal()?;[None,None,None]}
        [Some(a),None,None]=>[one(a)?,None,None],
        [None,Some(b),None]=>[None,one(b)?,None],
        [None,None,Some(c)]=>[None,None,one(c)?],
        [Some(a),Some(b),None]=>{let [a,b]=two(a,b)?;[a,b,None]}
        [Some(a),None,Some(c)]=>{let [a,c]=two(a,c)?;[a,None,c]}
        [None,Some(b),Some(c)]=>{let [b,c]=two(b,c)?;[None,b,c]}
        [Some(a),Some(b),Some(c)]=>PreparedResult::finish_three_for_return([a,b,c])
            .map(|out|out.map(Some)).map_err(|(error,_)|error)?,
    };
    Ok(from_checked([area,curves,points]))
}

/// 仅接收已核验且在同一账目完成移交的几何载荷。
pub(super) fn from_checked([area,curves,points]:[Option<SharedBuffer<u32>>;3])->PublishedErosion {
    PublishedErosion {area:area.map_or_else(PublishedAlgebraicRegion::empty,PublishedAlgebraicRegion::from_general),
        curves:PublishedErosionCurves(curves),points:PublishedErosionPoints(points)}
}

fn prepare<'l>(
    source:&PublishedRegion,radius:u32,regular:bool,cancel:CancellationToken<'_>,ledger:&'l ResourceLedger,
    mut stage:impl FnMut(&'static str),
) -> Result<Pending<'l>> {
    if source.edge_count()==0 {return Ok([None,None,None]);}
    let construct=cancel_at(ErrorStage::CandidateConstruction);
    let validate=cancel_at(ErrorStage::CandidateValidation);
    let mut g=Geometry::new(ledger,cancel).map_err(construct)?;
    let f=Fragments::neighborhood(source,radius,true,&mut g,ledger).map_err(construct)?;
    stage("生成");
    check::check_open(&mut g,source,radius,&f,ledger).map_err(validate)?;
    let mut roles=filled(ledger,f.pieces.len(),strata::ORIGINAL,cancel).map_err(validate)?;
    for (id,block) in f.blocks.as_slice().iter().enumerate() {
        observe(cancel).map_err(validate)?;
        if !matches!(block.kind,BlockKind::Original) {
            for role in &mut roles.as_mut_slice()[block.range[0]..block.range[1]] {*role=id;}
        }
    }
    stage("来源核验");
    let a=Arrangement::construct(&mut g,&f,ledger).map_err(construct)?;
    stage("排列");
    let deltas=check::embedding_roles::<2>(&mut g,&f,&a,ledger,|i|usize::from(roles.as_slice()[i]!=strata::ORIGINAL))
        .map_err(validate)?;
    stage("嵌入核验");
    let delta=|i|deltas.as_slice()[i];
    let coverage=Coverage::build_with(&mut g,&f,&a,ledger,0b0010,delta).map_err(construct)?;
    let bound=i64::try_from(f.blocks.len()).map_err(|_|capacity_error())?;
    coverage.verify_with(&mut g,&a,&f,ledger,|[material,blocked]|material&&!blocked,[1,bound],delta)
        .map_err(validate)?;
    drop(deltas);
    let edge=Boundary::extract(&a,&coverage,ledger,cancel).map_err(construct)?;
    stage("开面与游走");
    let area=if edge.edges.len()==0 {
        let n=a.atoms.len().checked_mul(2).ok_or_else(capacity_error)?;
        for half in 0..n {
            observe(cancel).map_err(validate)?;
            require(!coverage.selects(half))?;
        }
        None
    } else {
        let runs=Runs::coalesce(&mut g,&f,&a,&coverage,&edge,ledger).map_err(construct)?;
        Some(packing::prepare(&mut g,&f,&a,&coverage,&edge,&runs,ledger).map_err(construct)?)
    };
    stage("面积冻结");
    if regular || radius==0 {return Ok([area,None,None]);}
    let strata=strata::select(&mut g,&f,&a,&coverage,roles.as_slice(),ledger).map_err(validate)?;
    let runs=curves::coalesce(&mut g,&f,&a,strata.curves.as_slice(),ledger).map_err(construct)?;
    stage("严格覆盖与余曲线归并");
    let curves=freeze::curves(&mut g,&a,&f,runs.as_slice(),ledger).map_err(construct)?;
    let points=freeze::points(&g,&a,strata.points.as_slice(),ledger).map_err(construct)?;
    stage("余曲线和点冻结");
    Ok([area,curves,points])
}

fn fixed_control(empty:bool,ordinary:bool,outer:u64)->Result<u64> {
    let base=size_of::<([ResourceLedger;2],[Result<ResourceLedger>;2],[&PublishedRegion;4],
        [Result<PublishedErosion>;4],[CancellationToken<'_>;4],[Pending<'_>;4],[u64;8])>() as u64;
    let base=base.checked_add(outer).ok_or_else(capacity_error)?;
    if empty {return base.checked_add(resource_entry_control_cost::<u32>()?).ok_or_else(capacity_error);}
    let extra=size_of::<([Coverage<'_,2>;2],[cosmos_runtime::BudgetedScratch<'_,usize>;18],
        [cosmos_runtime::BudgetedScratch<'_,[i64;2]>;6],[super::buffer::Buffer<'_,u32>;8],
        [strata::Strata<'_>;2],[super::geometry::SourceEdge;4],[[super::numbers::Value;8];4],
        [[Option<SharedBuffer<u32>>;3];3],[super::topology::Runs<'_>;2])>() as u64;
    let multi=if ordinary {two_shared_results_control_cost::<u32>()?
        .checked_add(three_shared_results_control_cost::<u32>()?).ok_or_else(capacity_error)?} else {0};
    controls()?.checked_add(base).and_then(|n|n.checked_add(extra))
        .and_then(|n|n.checked_add(multi)).ok_or_else(capacity_error)
}
