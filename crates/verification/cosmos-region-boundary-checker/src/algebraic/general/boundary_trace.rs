//! 规范片子段的几何目录。各消费者独立生成和核对来源标签，仅共享行序、切点和共同交付。
mod directory;
pub(super) use directory::{Storage, Table};

use super::{
    PublishedAlgebraicRegion, buffer::{Buffer, filled}, erosion, events::Arrangement, topology::{Boundary, Runs},
};
use crate::error::{cancel_at, capacity_error, observe, observe_at, rejected, require};
use core::mem::size_of;
use cosmos_foundation::{CancellationToken, ErrorStage, Result};
use cosmos_memory::{BufferLayout, SharedBuffer};
use cosmos_runtime::{
    BudgetedBuffer, BudgetedScratch, PreparedResult, ResourceLedger, three_shared_results_control_cost, two_shared_results_control_cost,
};

pub(super) struct Pending<'l> {
    pub(super) region: PreparedResult<'l,u32>,
    pub(super) index: PreparedResult<'l,u32>,
    pub(super) knots: Option<PreparedResult<'l,u32>>,
}

pub(super) fn trace_control(outer: u64) -> Result<u64> {
    let controls = directory_control(outer)?;
    [two_shared_results_control_cost::<u32>()?, three_shared_results_control_cost::<u32>()?]
        .into_iter().try_fold(controls, |n,x| n.checked_add(x).ok_or_else(capacity_error))
}

pub(super) fn directory_control(outer: u64) -> Result<u64> {
    let extra = size_of::<(
        [Pending<'_>; 5], [Result<Option<Pending<'_>>>; 3], [Result<Storage>; 5],
        [Result<PreparedResult<'_,u32>>; 6], [[Option<SharedBuffer<u32>>; 3]; 4],
        [Buffer<'_,u32>; 12], [Buffer<'_,[u32;2]>; 4], [BudgetedScratch<'_,usize>; 10],
        [BudgetedScratch<'_,u32>; 6], [BudgetedScratch<'_,bool>; 4], [directory::Table<'_>; 6],
        [CancellationToken<'_>; 12], [usize; 100], [u32; 64],
    )>() as u64;
    outer.checked_add(extra).ok_or_else(capacity_error)
}

/// @pre 成品真边、目录及选中切点均已核验。归还暂存后才作最后一次取消裁决。
pub(super) fn finish(
    pending: Result<Option<Pending<'_>>>, cancel: CancellationToken<'_>, ledger: &ResourceLedger,
    before_commit: impl FnOnce(),
) -> Result<directory::Storage> {
    let result = pending.and_then(|pending| {
        before_commit();
        observe_at(cancel, ErrorStage::Commit)?;
        let Some(Pending { region, index, knots }) = pending else {
            ledger.seal()?;
            return Ok(directory::Storage {
                region: PublishedAlgebraicRegion::empty(), index: None, knots: erosion::checked_points(None),
            });
        };
        let (area, directory, points) = if let Some(knots) = knots {
            let [a,b,c] = PreparedResult::finish_three_for_return([region,index,knots]).map_err(|(e,_)| e)?;
            (a,b,Some(c))
        } else {
            let [a,b] = PreparedResult::finish_two_for_return([region,index]).map_err(|(e,_)| e)?;
            (a,b,None)
        };
        Ok(directory::Storage {
            region: PublishedAlgebraicRegion::from_general(area), index: Some(directory),
            knots: erosion::checked_points(points),
        })
    });
    if result.is_err() { ledger.seal()?; }
    result
}

pub(super) fn small(n: usize) -> Result<u32> { u32::try_from(n).map_err(|_| capacity_error()) }

/// 对冻结后的实际字序列调用本种来源的反查，再准备独立共享结果。
pub(super) fn freeze<'l>(
    words: Buffer<'l, u32>, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    verify: impl FnOnce(&[u32]) -> Result<()>,
) -> Result<PreparedResult<'l, u32>> {
    let len = words.len();
    let mut output = BudgetedBuffer::try_allocate(ledger,BufferLayout::for_capacity(len as u64)?)?;
    let mut loan = output.loan();
    for chunk in words.as_slice().chunks(256) {
        observe(cancel)?;
        for &x in chunk { loan.append(x)?; }
    }
    drop(words);
    let frozen = output.freeze(len).map_err(|(e,_)| e)?;
    verify(frozen.as_slice()).map_err(cancel_at(ErrorStage::CandidateValidation))?;
    frozen.try_prepare_shared().map_err(|(e, _)| e)
}

pub(super) struct Header<'l> {
    pub(super) words: Buffer<'l, u32>,
    pub(super) selected: BudgetedScratch<'l, bool>,
    pub(super) rows: BudgetedScratch<'l, u32>,
    pub(super) base: usize,
}

/// @pre packing 已将游程和沿真实后继覆盖的连续原子绑定到最终规范片号。
/// @post 每个成品原子一行。切点按已检排列的顶点序紧排。行偏移和标签由各自来源写入。
pub(super) fn header<'l>(
    a: &Arrangement<'_>, b: &Boundary<'_>, runs: &Runs<'_>, ledger: &'l ResourceLedger,
    cancel: CancellationToken<'_>,
) -> Result<Header<'l>> {
    let (m,n) = (runs.edges.len(), b.edges.len());
    let (pieces,spans) = (small(m)?, small(n)?);
    let base = n.checked_mul(2).and_then(|v| v.checked_add(m)).and_then(|v| v.checked_add(4))
        .ok_or_else(capacity_error)?;
    let mut rows = filled(ledger, a.atoms.len(), u32::MAX, cancel)?;
    let mut selected = filled(ledger, a.vertices.len(), false, cancel)?;
    let mut ends = Buffer::new(ledger,n)?;
    let mut words = Buffer::new(ledger,base)?;
    words.extend(&[pieces,spans],cancel)?;
    for run in runs.edges.as_slice() {
        observe(cancel)?;
        words.push(small(ends.len())?,cancel)?;
        let mut edge = run.first;
        loop {
            observe(cancel)?;
            let e = b.edges.as_slice()[edge];
            rows.as_mut_slice()[e.half/2] = small(ends.len())?;
            if edge == run.last {
                ends.push(usize::MAX,cancel)?;
                break;
            }
            let v = a.atoms.as_slice()[e.half/2].ends[1-e.half%2];
            selected.as_mut_slice()[v] = true;
            ends.push(v,cancel)?;
            edge = e.successor;
        }
    }
    require(ends.len() == n)?;
    words.push(spans,cancel)?;
    let mut rank = filled(ledger, a.vertices.len(), u32::MAX, cancel)?;
    let mut count = 0u32;
    for (i,&keep) in selected.as_slice().iter().enumerate() {
        observe(cancel)?;
        if keep {
            rank.as_mut_slice()[i] = count;
            count = count.checked_add(1).ok_or_else(capacity_error)?;
        }
    }
    for &v in ends.as_slice() {
        observe(cancel)?;
        words.push(if v == usize::MAX { u32::MAX } else { rank.as_slice()[v] }, cancel)?;
    }
    drop(rank);
    drop(ends);
    Ok(Header { words, selected, rows, base })
}

/// @brief 从游程真实后继和有向半边核对冻结目录，独立重建原子与行的对应。
/// @pre 游程自身已通过成品规范边检查。由各来源提供本行语义并继续核销全部经过。
/// @complexity 除来源核验外，按顶点、成品片及原子线性处理，暂存 O(V+A)。
pub(super) fn check_header<'a, 'l>(
    a: &Arrangement<'_>, b: &Boundary<'_>, runs: &Runs<'_>, words: &'a [u32], selected: &[bool],
    ledger: &'l ResourceLedger, cancel: CancellationToken<'_>, check: impl Fn(usize, &[u32]) -> Result<()>,
) -> Result<(Table<'a>, BudgetedScratch<'l, usize>)> {
    let t = Table::read(words).ok_or_else(rejected)?;
    require(selected.len() == a.vertices.len() && t.ends.len() == b.edges.len())?;
    require(t.pieces.len()-1 == runs.edges.len() && t.pieces[0] == 0 && t.offsets[0] == 0)?;
    require(t.pieces[runs.edges.len()] as usize == t.ends.len()
        && t.offsets[t.ends.len()] as usize == t.labels.len())?;

    let mut by_atom = filled(ledger, a.atoms.len(), usize::MAX, cancel)?;
    let mut knots = filled(ledger, a.vertices.len(), u32::MAX, cancel)?;
    for (piece,run) in runs.edges.as_slice().iter().enumerate() {
        observe(cancel)?;
        let rows = t.range(piece).ok_or_else(rejected)?;
        let end = rows.end;
        let mut cursor = run.first;
        for row in rows {
            observe(cancel)?;
            let edge = b.edges.as_slice().get(cursor).ok_or_else(rejected)?;
            let atom = edge.half/2;
            let slot = &mut by_atom.as_mut_slice()[atom];
            require(*slot == usize::MAX)?;
            *slot = row;
            require(t.offsets[row] < t.offsets[row+1])?;
            check(edge.half, t.sources(row).ok_or_else(rejected)?)?;
            let final_row = row+1 == end;
            let id = t.ends[row];
            require((cursor == run.last) == final_row && (id == u32::MAX) == final_row)?;
            if !final_row {
                // 从后继半边起点反查切号，不取生产侧记录的前边终点。
                cursor = edge.successor;
                let next = b.edges.as_slice().get(cursor).ok_or_else(rejected)?.half;
                let v = a.atoms.as_slice()[next/2].ends[next%2];
                let old = &mut knots.as_mut_slice()[v];
                require(*old == u32::MAX || *old == id)?;
                *old = id;
            }
        }
    }
    let mut next = 0u32;
    for (&id,&keep) in knots.as_slice().iter().zip(selected) {
        observe(cancel)?;
        require(keep == (id != u32::MAX))?;
        if keep {
            require(id == next)?;
            next = next.checked_add(1).ok_or_else(capacity_error)?;
        }
    }
    drop(knots);
    Ok((t, by_atom))
}
