//! 贯通材料、参数、源根、独立核验与最终自持结果的同步资源账。
use cosmos_region_boundary::line_section::{self, Candidate};
use super::{adapt, check, proof::Change, table::{Root, Table}, super::{
    candidate::{Endpoint, Span}, encoding, entry as projection, PublishedAlgebraicProjection as Image,
    super::{AlgebraicDistanceSource as Source, Arena, Edge, Feature, Scalar},
}};
use crate::{
    LineProjectionCost, LineProjectionFrame, PublishedRegionRef,
    algebraic::general::buffer::Buffer,
    error::{cancel_at,capacity_error,observe_at},
    publication::line_projection::{frame_inputs, validate_frame}, region_boolean::WORKING_SET_LIMIT,
};
use core::mem::size_of;
use cosmos_foundation::{CancellationToken, ErrorStage::*, Result};
use cosmos_runtime::{BudgetedScratch,PreparedResult,ResourceLedger};

/// @brief 取普通或代数闭材料和整条有理直线的精确截面，包括孔边、共线段和孤点。
/// @pre 只读借用已发布区域。锚 O 与方向 d 为规范有理，d 非零，沿 O+t d 读取参数。
/// @post 返回独立持有的闭区间集和实际受控成本。取消或失败时不交付部分截面。
/// @complexity E 个真边片，K 个有效交点及共线端点，O(E+K log(K+1)) 次精确操作，
/// 另计位长和根式消元。每片至多两条根记录，字表空间按实际可达表达式计。
/// @thread_safety 同步独占算术区、暂存和检查依据，不在输入中缓存任何查询数据。
pub fn section(
    source: PublishedRegionRef<'_>, frame: LineProjectionFrame<'_>, cancel: CancellationToken<'_>, outer: u64,
) -> Result<(Image,LineProjectionCost)> {
    let ledger = budget(source,frame,cancel,outer,WORKING_SET_LIMIT)?;
    execute(source,frame,&ledger,cancel,|_,_,_| {},|_| {},|| {})
}

pub(super) fn budget(
    source: PublishedRegionRef<'_>, frame: LineProjectionFrame<'_>, cancel: CancellationToken<'_>, outer: u64, limit: u64,
) -> Result<ResourceLedger> {
    observe_at(cancel,InputValidation)?;
    let local = size_of::<(
        [Source<'_>;8], [PublishedRegionRef<'_>;8], [Feature;4], [Edge;6], [Scalar;96],
        [Table<'_>;4], [Root;12], [Buffer<'_,Root>;4], [Candidate<'_,Endpoint>;4],
        [BudgetedScratch<'_,usize>;3],
        [BudgetedScratch<'_,Option<Change>>;5], [Option<Change>;16], [usize;48],
    )>() as u64;
    let outer = outer.checked_add(local).ok_or_else(capacity_error)?;
    projection::budget(Source::Boundary(source),frame,cancel,outer,limit)
}

pub(super) fn execute(
    source: PublishedRegionRef<'_>, frame: LineProjectionFrame<'_>, ledger: &ResourceLedger, cancel: CancellationToken<'_>,
    before_check: impl FnOnce(&mut [Root], &mut [usize], &mut [Span]),
    before_freeze: impl FnOnce(&mut [u32]), before_commit: impl FnOnce(),
) -> Result<(Image,LineProjectionCost)> {
    let prepared = prepare(source,frame,ledger,cancel,before_check,before_freeze);
    projection::finish(ledger,cancel,prepared,before_commit)
}

fn prepare<'l>(
    source: PublishedRegionRef<'_>, frame: LineProjectionFrame<'_>, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    before_check: impl FnOnce(&mut [Root], &mut [usize], &mut [Span]), before_freeze: impl FnOnce(&mut [u32]),
) -> Result<(PreparedResult<'l,u32>,usize)> {
    let mut digits = [[0;2];4];
    let inputs = frame_inputs(frame,&mut digits);
    observe_at(cancel,InputValidation)?;
    validate_frame(inputs,ledger,cancel)?;
    observe_at(cancel,CandidateConstruction)?;
    let make = cancel_at(CandidateConstruction);
    let mut w = Arena::new(ledger,cancel).map_err(make)?;
    let mut table = adapt::collect(&mut w,source,inputs).map_err(make)?;
    let Candidate {mut order,mut rows} = line_section::sweep(
        table.roots.as_slice(),ledger,cancel,|a,b| a.compare(b,table.words(),&mut w),
    ).map_err(make)?;
    before_check(table.roots.as_mut_slice(),order.as_mut_slice(),rows.as_mut_slice());
    let frozen = encoding::freeze(&mut w,inputs,rows.as_slice(),|r| table.records(r),before_freeze).map_err(make)?;
    drop(w);
    observe_at(cancel,CandidateValidation)?;
    let validate = cancel_at(CandidateValidation);
    let mut scratch = Arena::new(ledger,cancel).map_err(validate)?;
    let count = check::verify(&mut scratch,source,inputs,&table,order.as_slice(),rows.as_slice(),frozen.as_slice()).map_err(validate)?;
    drop((scratch,rows,order,table));
    observe_at(cancel,Commit)?;
    let result = frozen.try_prepare_shared().map_err(|(e,_)|e)?;
    Ok((result,count))
}
