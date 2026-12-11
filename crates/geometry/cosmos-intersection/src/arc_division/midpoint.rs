//! 用精确对拓候选选择有向非整圆弧中点。

use super::{
    ArcMidpoint, arc,
    complex_table::{array_mut, slots},
    invariant, location,
    midpoint_coordinates::{shift, view},
    midpoint_relative::relative,
    verify_arc_midpoint,
};
use crate::{
    ExactPoint, FragmentPointLocation, PointInput, QualifiedFragment, overlap_preflight::observe,
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_numeric::{FieldArithmetic, FieldStorage, QuadraticComparisonCapacity, RationalSlot};

/// 构建合法有向非整圆弧的唯一精确中点，或证明其整点域超出当前支持域。
/// 半圆按原向四分之一转向。其余从 W=uv 的域分类开方，再以精确开弧选对拓号。
/// 成功对最终坐标独立检查原圆、开弧及垂直平分条件。域外由定理 AI 的完整分支给出。
/// 93 个构造槽依次为两组临时点 8、标量 21、复坐标 48、乘加 6、域内根 10。
/// 检查另用 96 个有理槽及外层初始化比较区。只访问实际路径的有效幅值。
/// K 为最大输入分量位长，保守 O(K³) 位时间和 O(K) 位存储。无动态申请或共享写。
/// 输出仅借调用方独占幅值。非法、短区、取消和内部检查失败不返回域外。
pub fn arc_midpoint<'o>(
    source: QualifiedFragment<'_, '_, '_>,
    output: [[RationalSlot<'o>; 2]; 2],
    storage: &mut FieldStorage<'_, 93>,
    check: &mut FieldStorage<'_, 96>,
    (comparison, capacity): (&mut [u32], &QuadraticComparisonCapacity),
    cancel: CancellationToken<'_>,
) -> Result<ArcMidpoint<'o>> {
    observe(cancel)?;
    let input = arc(source)?;
    let (relative_output, rest) = storage.slots.split_at_mut(4);
    let (candidate_output, rest) = rest.split_at_mut(4);
    let (values, remainder) = rest.split_at_mut(21);
    let [x, y, u, v] = slots(relative_output)?;
    let Some((candidate, directed)) = relative(
        &input,
        [[x, y], [u, v]],
        array_mut(values)?,
        remainder,
        &mut storage.arithmetic,
        cancel,
    )?
    else {
        return Ok(ArcMidpoint::OutsideDomain);
    };

    let center = [input.circle.h, input.circle.k];
    let [a, b, c, d] = slots(candidate_output)?;
    let (views, _) = values.split_at_mut(3);
    let views = array_mut(views)?;
    let mut ops = FieldArithmetic {
        workspace: &mut storage.arithmetic,
        cancel,
    };
    let reverse = if directed {
        false
    } else {
        let tentative = shift(&candidate, center, false, [[a, b], [c, d]], &mut ops)?;
        let [x, y] = point_view(&tentative, views, cancel)?;
        location(
            source,
            &input,
            PointInput { x: &x, y: &y },
            (comparison, capacity),
            cancel,
        )? != FragmentPointLocation::Interior
    };
    let point = shift(&candidate, center, reverse, output, &mut ops)?;
    let [x, y] = point_view(&point, views, cancel)?;
    if !verify_arc_midpoint(
        source,
        PointInput { x: &x, y: &y },
        check,
        (comparison, capacity),
        cancel,
    )? {
        return Err(invariant());
    }
    Ok(ArcMidpoint::InDomain(point))
}

fn point_view<'s, 'o>(
    p: &'s ExactPoint<'o>,
    work: &mut [RationalSlot<'_>; 3],
    cancel: CancellationToken<'_>,
) -> Result<[cosmos_numeric::QuadraticRef<'s, 'o, 'o>; 2]> {
    Ok([view(p.x(), work, cancel)?, view(p.y(), work, cancel)?])
}
