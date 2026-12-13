//! 两组已发布的一维支撑求完整交。开放线网和两套真边界都不在此填充面积。
mod pair;
mod verify;
#[cfg(test)]
mod tests;

use super::{Arrangement, Geometry, Input, WORKING_SET_LIMIT, check, ordinary, source};
use crate::algebraic::general::{
    buffer::filled, erosion::{self, Pending, PublishedErosion}, generate::Fragments,
};
use crate::error::{cancel_at, capacity_error, observe, observe_at, require};
use core::mem::size_of;
use cosmos_foundation::{CancellationToken, ErrorStage, Result};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use cosmos_support_checker::PublishedSupport;
use pair::Pair;

/// @brief 只相交两份实际边界，外壳、孔壁和岛边均参与。内部重叠不遮盖交点。
/// @pre 两份普通或代数区域在同一坐标系，允许空集与别名。
/// @post 面积为空。全部非零公共曲段取闭包，未被曲段覆盖的公共点各自只列一次。
/// @complexity 一次共同排列，另按原子、顶点和真实经过线性处理，精确字长另计。
/// @thread_safety 同步只读。失败、超预算或取消无部分结果，成功结果不借用输入。
pub fn intersect_published_boundaries(
    inputs: [Input<'_>; 2], cancel: CancellationToken<'_>, outer: u64,
) -> Result<PublishedErosion> {
    evaluate(Pair::Regions(inputs), cancel, outer)
}

/// 已发布规范线集与真实材料边界的普通交，保留横穿、接触与重合部分。
pub fn intersect_wire_published_boundary(
    wire: &PublishedSupport, input: Input<'_>, cancel: CancellationToken<'_>, outer: u64,
) -> Result<PublishedErosion> {
    evaluate(Pair::Wire(input, wire), cancel, outer)
}

fn evaluate(pair: Pair<'_>, cancel: CancellationToken<'_>, outer: u64) -> Result<PublishedErosion> {
    observe_at(cancel, ErrorStage::InputValidation)?;
    let ledger = budget(pair, cancel, outer, WORKING_SET_LIMIT)?;
    execute(pair, cancel, &ledger, || {})
}

struct Selected<'l> {
    curves: BudgetedScratch<'l, bool>,
    points: BudgetedScratch<'l, bool>,
}

fn budget(pair: Pair<'_>, cancel: CancellationToken<'_>, outer: u64, limit: u64) -> Result<ResourceLedger> {
    observe_at(cancel, ErrorStage::ResourceAdmission)?;
    let geometry = match pair {
        Pair::Regions(inputs) => Input::borrowed(inputs)?,
        Pair::Wire(area, wire) => area.borrowed_bytes()?.checked_add(wire.borrowed_bytes()?)
            .ok_or_else(capacity_error)?,
    };
    let borrowed = geometry.checked_add(cancel.borrowed_state_bytes() as u64).ok_or_else(capacity_error)?;
    let extra = size_of::<(
        [Pair<'_>; 8], [&PublishedSupport; 6], [Result<Selected<'_>>; 4],
        [Result<(Fragments<'_>, usize)>; 3], [Result<Arrangement<'_>>; 2],
        [BudgetedScratch<'_, [i64; 2]>; 3], [BudgetedScratch<'_, u8>; 5],
        [BudgetedScratch<'_, bool>; 4], [CancellationToken<'_>; 6], [usize; 72], [u8; 48],
    )>() as u64;
    let fixed = ordinary::control(outer)?.checked_add(extra).ok_or_else(capacity_error)?;
    ResourceLedger::new(borrowed, fixed, limit, limit)
}

fn execute(
    pair: Pair<'_>, cancel: CancellationToken<'_>, ledger: &ResourceLedger, before_commit: impl FnOnce(),
) -> Result<PublishedErosion> {
    let result = prepare(pair, cancel, ledger).and_then(|pending| {
        before_commit();
        observe_at(cancel, ErrorStage::Commit)?;
        erosion::finish(pending, ledger)
    });
    if result.is_err() { ledger.seal()?; }
    result
}

fn prepare<'l>(
    pair: Pair<'_>, cancel: CancellationToken<'_>, ledger: &'l ResourceLedger,
) -> Result<Pending<'l>> {
    let empty = match pair {
        Pair::Regions([a, b]) => a.len() == 0 || b.len() == 0,
        Pair::Wire(area, wire) => area.len() == 0 || wire.edge_count() == 0,
    };
    if empty { return Ok([None, None, None]); }
    let construct = cancel_at(ErrorStage::CandidateConstruction);
    let validate = cancel_at(ErrorStage::CandidateValidation);
    let mut g = Geometry::new(ledger, cancel).map_err(construct)?;
    let (fragments, split) = match pair {
        Pair::Regions(inputs) => {
            let (f, split) = source::stage(&mut g, inputs, ledger).map_err(construct)?;
            source::verify(&mut g, &f, split, inputs).map_err(validate)?;
            (f, split)
        }
        Pair::Wire(input, wire) => {
            let (f, split) = source::stage_wire(&mut g, input, wire, ledger).map_err(construct)?;
            source::verify_wire(&mut g, &f, split, input, wire).map_err(validate)?;
            (f, split)
        }
    };
    let a = Arrangement::construct_published(&mut g, &fragments, split, ledger).map_err(construct)?;
    let deltas = check::embedding_pair(&mut g, &fragments, &a, split, ledger).map_err(validate)?;
    let selected = select(&a, deltas.as_slice(), ledger, cancel).map_err(construct)?;
    drop(deltas);
    verify::check(&a, split, &selected, ledger, cancel).map_err(validate)?;
    let [curves, points] = erosion::freeze_contacts(
        &mut g, &a, &fragments, selected.curves.as_slice(), selected.points.as_slice(), ledger,
    ).map_err(construct)?;
    Ok([None, curves, points])
}

/// @pre 每个开原子在每侧最多一次真实经过，实际交点均已切开。
/// @post 两侧均经过的开原子取闭包。两侧均入射且未被该闭包覆盖的顶点单列。
fn select<'l>(
    a: &Arrangement<'_>, deltas: &[[i64; 2]], ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<Selected<'l>> {
    require(deltas.len() == a.atoms.len())?;
    let mut curves = filled(ledger, a.atoms.len(), false, cancel)?;
    let mut flags = filled(ledger, a.vertices.len(), 0u8, cancel)?;
    for (i, &[left, right]) in deltas.iter().enumerate() {
        observe(cancel)?;
        // 两侧方向相反时总和可以为零。分列判定，第三位记录已属于共同曲段闭包。
        let mask = u8::from(left != 0) | (u8::from(right != 0) << 1);
        curves.as_mut_slice()[i] = mask == 3;
        let ends = if mask == 3 { 7 } else { mask };
        for v in a.atoms.as_slice()[i].ends { flags.as_mut_slice()[v] |= ends; }
    }
    let mut points = filled(ledger, a.vertices.len(), false, cancel)?;
    for (slot, &bits) in points.as_mut_slice().iter_mut().zip(flags.as_slice()) {
        observe(cancel)?;
        *slot = bits == 3;
    }
    Ok(Selected { curves, points })
}
