use super::{
    capacity::overflow,
    geometry::{Geometry, carrier},
    height_key::HeightKey,
    projection::partition,
    rational_work::{Scratch, integer},
    storage::ProbeHeightSlot,
};
use crate::{
    PrimitiveFragment, event_merge::sort::try_sort, overlap_preflight::observe,
    rational_steps::put, storage::slots,
};
use cosmos_foundation::Result;
use cosmos_numeric::{
    QuadraticBranch, RationalRef, RationalSlot, add_rational, div_rational, mul_rational,
    sub_rational,
};
use core::cmp::Ordering::{Equal, Less};

/// @brief 登记全批坏高度并精确排序去重。
/// 水平直线的高度由该线上任一实际片段端点覆盖。同圆重复出现无妨，两处水平
/// 相切高度即便在实际弧外也登记。B 为登记数，O(B log(B+1)) 次精确比较。
pub(super) fn arrange<'s>(
    heights: &'s mut [ProbeHeightSlot],
    geom: &mut Geometry<'_, '_>,
) -> Result<&'s [ProbeHeightSlot]> {
    let mut used = 0;
    for vertex in 0..geom.skeleton.vertex_count() {
        observe(geom.cancel)?;
        heights[used] = ProbeHeightSlot(HeightKey::Vertex(vertex));
        used += 1;
    }
    for atom in 0..geom.skeleton.rotation().events().edge_count() {
        observe(geom.cancel)?;
        if matches!(carrier(geom.skeleton, atom)?, PrimitiveFragment::Arc { .. }) {
            for branch in [QuadraticBranch::Negative, QuadraticBranch::Positive] {
                heights[used] = ProbeHeightSlot(HeightKey::Extremum(atom, branch));
                used += 1;
            }
        }
    }
    let heights = &mut heights[..used];
    try_sort(heights, |a, b| geom.bound_y_order(a.0, b.0))?;
    let mut distinct = 0;
    for current in 0..used {
        observe(geom.cancel)?;
        if distinct == 0 || geom.bound_y_order(heights[distinct - 1].0, heights[current].0)? != Equal {
            heights[distinct] = heights[current];
            distinct += 1;
        }
    }
    Ok(&heights[..distinct])
}

/// @brief 求矩形开纵区间内不与全批坏高度相等的有理数。
/// M 个坏值对应 M+1 个不同候选。试中点若恰为一个坏值，取仍满足格点数
/// 大于坏值数的一侧；排序去重使秩计数有效。最多 O(log(M+2)) 次有理构造及
/// O(log²(M+2)) 次精确比较，返回值只借输出槽。
pub(super) fn choose<'o>(
    bounds: &[RationalRef<'_, '_>; 2],
    mut bad: &[ProbeHeightSlot],
    output: RationalSlot<'o>,
    geom: &mut Geometry<'_, '_>,
    scratch: &mut Scratch<'_, '_>,
) -> Result<RationalRef<'o, 'o>> {
    let divisor = bad.len().checked_add(2).ok_or_else(overflow)?;
    let mut first = 1;
    let mut end = divisor;
    let selected = output;
    loop {
        observe(geom.cancel)?;
        let middle = first + (end - first) / 2;
        let y = grid(
            bounds,
            middle,
            divisor,
            RationalSlot {
                numerator: selected.numerator,
                denominator: selected.denominator,
            },
            scratch,
        )?;
        let i = partition(bad, |value| Ok(geom.y_against(value.0, &y)? == Less))?;
        if i == bad.len() || geom.y_against(bad[i].0, &y)? != Equal {
            return grid(bounds, middle, divisor, selected, scratch);
        }
        if middle - first > i {
            end = middle;
            bad = &bad[..i];
        } else {
            first = middle + 1;
            bad = &bad[i + 1..];
        }
    }
}

fn grid<'o>(
    [bottom, top]: &[RationalRef<'_, '_>; 2],
    step: usize,
    divisor: usize,
    output: RationalSlot<'o>,
    scratch: &mut Scratch<'_, '_>,
) -> Result<RationalRef<'o, 'o>> {
    let [num, den, length, scaled, offset] = slots::<5>(scratch.values, scratch.words);
    let (op, cancel) = (&mut scratch.operations, scratch.cancel);
    let num = integer(
        u64::try_from(step).map_err(|_| overflow())?,
        num,
        op,
        cancel,
    )?;
    let den = integer(
        u64::try_from(divisor).map_err(|_| overflow())?,
        den,
        op,
        cancel,
    )?;
    let length = put(sub_rational, top, bottom, length, op, cancel)?;
    let scaled = put(mul_rational, &length, &num, scaled, op, cancel)?;
    let offset = put(div_rational, &scaled, &den, offset, op, cancel)?;
    put(add_rational, bottom, &offset, output, op, cancel)
}
