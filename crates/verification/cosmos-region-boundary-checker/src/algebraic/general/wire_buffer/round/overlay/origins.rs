//! 双批普通交的余线与孤点来源。同一原始经过顺序只读绑定一次，成对来源按两列保留。
mod directory;
mod encode;
mod verify;
#[cfg(test)]
mod tests;
pub use directory::{PublishedRoundIntersectionTrace, RoundIntersectionCurve, RoundIntersectionPoint};

use super::{Arrangement, CancellationToken, ErrorStage, Fragments, Pending, ResourceLedger, Result, RoundSupport,
    WORKING_SET_LIMIT, capacity_error, erosion, observe_at, ordinary, require};
use crate::algebraic::general::buffer::{Buffer,filled};
use crate::error::{cancel_at,observe,rejected};
use core::mem::size_of;
use cosmos_memory::SharedBuffer;
use cosmos_runtime::{BudgetedScratch, PreparedResult, four_shared_results_control_cost};

type Ready<'l> = (Pending<'l>, Option<PreparedResult<'l,u32>>);

/// @brief 一次解析普通交，附带全部低维余部的左右原始材料出现。
/// @pre 两侧各至多 u32::MAX 项，外层受控槽已计入 outer。非法原号按拼接位置报告。
/// @post 曲段行按原子顺序、点行按坐标字典序。每侧以自身原号解释，重复原料不丢失。
/// @complexity 一次完整双批排列，新增扫描按原子、顶点、原片经过线性计费，
/// 对有关经过排序 O(S log(S+1))，无需展开每行的两侧配对。
/// @thread_safety 两切片允许重叠，只读至返回。失败、取消或预算不足无部分交付。
pub fn trace_round_batches_intersection(
    inputs: [&[RoundSupport];2], cancel: CancellationToken<'_>, outer: u64,
) -> Result<PublishedRoundIntersectionTrace> {
    super::super::validate_sizes(inputs.map(<[RoundSupport]>::len),cancel)?;
    let ledger = budget(inputs,cancel,outer,WORKING_SET_LIMIT)?;
    execute(inputs,cancel,&ledger,|| {})
}

fn budget(
    inputs: [&[RoundSupport];2], cancel: CancellationToken<'_>, outer: u64, limit: u64,
) -> Result<ResourceLedger> {
    let extra = size_of::<(
        [Ready<'_>; 6], [Result<Option<Ready<'_>>>; 4], [Result<PublishedRoundIntersectionTrace>; 5],
        [[Option<SharedBuffer<u32>>;4]; 5], [Result<PreparedResult<'_,u32>>; 4], [Buffer<'_,u32>; 6],
        [Buffer<'_,[u32;3]>; 4], [BudgetedScratch<'_,usize>; 10], [directory::Table<'_>; 5],
        [CancellationToken<'_>; 8], [usize; 84], [u32; 48], [[&[RoundSupport]; 2]; 6],
    )>() as u64;
    let four = four_shared_results_control_cost::<u32>()?;
    let fixed = outer.checked_add(extra).and_then(|n| n.checked_add(four))
        .ok_or_else(capacity_error)?;
    super::budget(inputs,cancel,fixed,limit)
}

fn execute(
    inputs: [&[RoundSupport];2], cancel: CancellationToken<'_>, ledger: &ResourceLedger,
    before_commit: impl FnOnce(),
) -> Result<PublishedRoundIntersectionTrace> {
    let result = prepare(inputs,cancel,ledger).and_then(|ready| {
        before_commit();
        observe_at(cancel,ErrorStage::Commit)?;
        finish(ready,ledger)
    });
    if result.is_err() { ledger.seal()?; }
    result
}

fn prepare<'l>(
    inputs: [&[RoundSupport];2], cancel: CancellationToken<'_>, ledger: &'l ResourceLedger,
) -> Result<Ready<'l>> {
    let result = super::with_overlay(inputs,None,cancel,ledger,|g,f,a,coverage,split| {
        ordinary::collect_with(g,f,a,coverage,split,ledger, |curves,points| {
            encode::prepare(a,f,curves,points,inputs.map(<[RoundSupport]>::len),split,ledger,cancel)
                .map_err(cancel_at(ErrorStage::CandidateConstruction))
        })
    })?;
    Ok(result.unwrap_or(([None,None,None],None)))
}

// 每个有低维几何的结果携带恰好一份绑定目录。区分二、三、四份载荷，成功关闭后只移动所有者。
fn finish(
    (parts, index): Ready<'_>, ledger: &ResourceLedger,
) -> Result<PublishedRoundIntersectionTrace> {
    let Some(d) = index else {
        require(parts[1].is_none() && parts[2].is_none())?;
        return Ok(PublishedRoundIntersectionTrace { parts: erosion::finish(parts,ledger)?, index: None });
    };
    let (geometry, index) = match parts {
        [Some(a),Some(b),Some(c)] => {
            let [a,b,c,d] = PreparedResult::finish_four_for_return([a,b,c,d]).map_err(|(e,_)| e)?;
            ([Some(a),Some(b),Some(c)],d)
        }
        [None,Some(b),Some(c)] => {
            let [b,c,d] = PreparedResult::finish_three_for_return([b,c,d]).map_err(|(e,_)| e)?;
            ([None,Some(b),Some(c)],d)
        }
        [Some(a),Some(b),None] => {
            let [a,b,d] = PreparedResult::finish_three_for_return([a,b,d]).map_err(|(e,_)| e)?;
            ([Some(a),Some(b),None],d)
        }
        [Some(a),None,Some(c)] => {
            let [a,c,d] = PreparedResult::finish_three_for_return([a,c,d]).map_err(|(e,_)| e)?;
            ([Some(a),None,Some(c)],d)
        }
        [None,Some(b),None] => {
            let [b,d] = PreparedResult::finish_two_for_return([b,d]).map_err(|(e,_)| e)?;
            ([None,Some(b),None],d)
        }
        [None,None,Some(c)] => {
            let [c,d] = PreparedResult::finish_two_for_return([c,d]).map_err(|(e,_)| e)?;
            ([None,None,Some(c)],d)
        }
        [_,None,None] => return Err(rejected()),
    };
    Ok(PublishedRoundIntersectionTrace { parts: erosion::from_checked(geometry), index: Some(index) })
}
