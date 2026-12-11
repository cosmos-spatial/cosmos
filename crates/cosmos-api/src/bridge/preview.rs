//! 精确端点等号及显示圆弧的近重合扫掠分支。
use super::{ExactEdge, GridScalar, TOKEN};
use crate::{ArcDirection, Error, ErrorCode, Result};
use cosmos_region_boundary_checker::GridArithmetic;
use cosmos_runtime::{ResourceLedger, resource_entry_control_cost};
use core::{cmp::Ordering, mem::size_of};

type Point<'a> = [GridScalar<'a>; 2];

pub fn exact_circle(edge: &ExactEdge<'_>, outer: u64) -> Result<bool> {
    if edge.arc.is_none() { return Ok(false); }
    if let Some([a, b]) = edge.point_ids { return Ok(a == b); }
    with_comparer(outer, |arith| {
        let [a, b] = edge.coordinates;
        Ok(arith.compare(a[0], b[0])?.is_eq() && arith.compare(a[1], b[1])?.is_eq())
    })
}

/// @brief 在端点显示角接近零时，从真值恢复顺时针或逆时针经过的长短分支。
/// @pre 两端点相异，属于同一解析圆和同一开放半圆。axes 优先检查显示中较稳健的轴。
/// @post 同一开放半圆上的垂轴坐标单调性给出真长短标记。
/// @complexity 最多六次现有精确比较，同账复用暂存。
pub fn preview_sweep(edge: &ExactEdge<'_>, axes: [usize; 2], outer: u64) -> Result<bool> {
    let (direction, _) = edge.arc.ok_or_else(display)?;
    let [h, k, _] = edge.carrier.ok_or_else(display)?;
    let order = with_comparer(outer, |arith| radial_order(arith, edge.coordinates, [h, k], axes))?;
    Ok(matches!((direction, order),
        (ArcDirection::Clockwise, Ordering::Greater)
        | (ArcDirection::Counterclockwise, Ordering::Less)))
}

fn radial_order(
    arithmetic: &mut GridArithmetic<'_, '_>, [a, b]: [Point<'_>; 2], center: Point<'_>, axes: [usize; 2],
) -> Result<Ordering> {
    for axis in axes {
        let side = arithmetic.compare(a[axis], center[axis])?;
        if side.is_eq() || side != arithmetic.compare(b[axis], center[axis])? { continue; }
        let other = 1 - axis;
        let order = arithmetic.compare(b[other], a[other])?;
        if order.is_eq() { break; }
        // 同一开放半圆的垂轴坐标严格单调。负半圆或交换轴都会反转读出符号。
        let flip = side.is_lt() != (axis == 1);
        return Ok(if flip { order.reverse() } else { order });
    }
    Err(display())
}

fn with_comparer<T>(
    outer: u64, run: impl FnOnce(&mut GridArithmetic<'_, '_>) -> Result<T>,
) -> Result<T> {
    const LIMIT: u64 = 16 * 1024 * 1024 * 1024;
    let control = size_of::<([Point<'_>; 6], [[f64; 2]; 8], [Ordering; 4], [ResourceLedger; 2])>() as u64;
    let fixed = outer.checked_add(GridArithmetic::control_bytes())
        .and_then(|v| v.checked_add(control))
        .and_then(|v| v.checked_add(resource_entry_control_cost::<u32>().ok()?))
        .ok_or_else(|| Error::new(ErrorCode::RepresentationCapacityExceeded))?;
    let ledger = ResourceLedger::new(0, fixed, LIMIT, LIMIT)?;
    let result = run(&mut GridArithmetic::new(&ledger, TOKEN));
    ledger.seal()?;
    result
}

fn display() -> Error { Error::new(ErrorCode::CoordinateOutOfRange) }
