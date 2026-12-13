//! 复用精确曲段、孤立点的冻结格式和多结果交付，不沿用内缩的筛选规则。
use super::{curves::{Run, direction, start}, freeze};
use super::super::{buffer::Buffer, events::Arrangement, generate::Fragments, geometry::Geometry};
use crate::error::{cancel_at, capacity_error, observe, rejected, require};
use cosmos_foundation::{ErrorStage, Result};
use cosmos_intersection::ArcDirection;
use cosmos_runtime::{PreparedResult, ResourceLedger};

/// 普通交在每个排列顶点保留分段。这样即使两段同载体，也不跨越可能与面积相接的顶点。
/// 每条入选原子只生成一个单片游程，低维数据在同一账内冻结后独立持有。
pub(in crate::algebraic::general) fn freeze_contacts<'l>(
    g: &mut Geometry<'_, '_>, a: &Arrangement<'_>, f: &Fragments<'_>,
    selected: &[bool], points: &[bool], ledger: &'l ResourceLedger,
) -> Result<[Option<PreparedResult<'l, u32>>; 2]> {
    require(points.len() == a.vertices.len())?;
    let curves = freeze_selected_curves(g, a, f, selected, ledger)?;
    Ok([curves, freeze::points(g, a, points, ledger)?])
}

/// 入选原子按原子号递增写入，曲段秩只在本次选择中有效。
pub(in crate::algebraic::general) fn freeze_selected_curves<'l>(
    g: &mut Geometry<'_, '_>, a: &Arrangement<'_>, f: &Fragments<'_>,
    selected: &[bool], ledger: &'l ResourceLedger,
) -> Result<Option<PreparedResult<'l, u32>>> {
    let cancel = g.eval.cancel;
    require(selected.len() == a.atoms.len())?;
    selected.len().checked_mul(2).ok_or_else(capacity_error)?;
    let mut runs = Buffer::new(ledger, 0)?;
    for (i, &include) in selected.iter().enumerate() {
        observe(cancel)?;
        if !include { continue; }
        let flip = matches!(a.atoms.as_slice()[i].arc, Some(ArcDirection::Clockwise));
        let half = 2*i + usize::from(flip);
        runs.push(Run { first: half, last: half }, cancel)?;
    }
    verify(a, selected, runs.as_slice(), cancel).map_err(cancel_at(ErrorStage::CandidateValidation))?;
    freeze::curves(g, a, f, runs.as_slice(), ledger)
}

/// 曲段读取约定弧向固定为逆时针。冻结前从实际半边核对方向和逐原子覆盖，
/// 拒绝错端、重复、跨原子或与面积重叠的低维游程。
fn verify(
    a: &Arrangement<'_>, selected: &[bool], runs: &[Run], cancel: cosmos_foundation::CancellationToken<'_>,
) -> Result<()> {
    let mut actual = runs.iter();
    for (i, &include) in selected.iter().enumerate() {
        observe(cancel)?;
        if !include { continue; }
        let run = actual.next().ok_or_else(rejected)?;
        let h = run.first;
        require(h == run.last && h/2 == i)?;
        require(match direction(a, h) {
            None => start(a,h) < start(a,h^1),
            Some(arc) => matches!(arc, ArcDirection::Counterclockwise),
        })?;
    }
    require(actual.next().is_none())
}
