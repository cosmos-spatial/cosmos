use super::{HorizontalPoint, MonotoneBranch};
use crate::{ArcDirection, PrimitiveFragment, SupportPredicates, overlap_preflight::invalid};
use cosmos_foundation::Result;
use cosmos_numeric::{QuadraticBranch, QuadraticRef, RadicalRef};
use core::cmp::Ordering::{Equal, Greater, Less};

/// @brief 按真实上下极点切分闭片段，为精确水平射线提供至多三个单调分支。
/// @pre 片段非退化，端点及载体已通过契约检查，比较许可覆盖其有理分量。
/// @post 分支闭包恰覆盖原片。各非水平支的 y 区间有正长度，排序端点不改变其载体根支。
/// @complexity 固定次数的精确二次比较，独占 O(L) 位工作区，L 为比较许可位数。
pub fn split_horizontal(fragment: PrimitiveFragment<'_, '_, '_>, predicates: &mut SupportPredicates<'_, '_>)
    -> Result<[Option<MonotoneBranch>; 3]>
{
    use HorizontalPoint::{End, Pole, Start};
    use QuadraticBranch::{Negative, Positive};

    let PrimitiveFragment::Arc { circle, direction, .. } = fragment else {
        return Ok([Some(piece(fragment, Start, End, None, predicates)?), None, None]);
    };
    let start_y = Start.coordinate(fragment, 1)?;
    let end_y = End.coordinate(fragment, 1)?;
    let minimum = RadicalRef::new(circle.k, Negative, circle.radius_squared)?;
    let maximum = RadicalRef::new(circle.k, Positive, circle.radius_squared)?;
    let [_, [low, high]] = predicates.fragment_bounds(fragment)?;
    let bottom_inside = predicates.bound_scalars(low, minimum)? == Equal
        && predicates.bound_scalars(start_y, minimum)? != Equal
        && predicates.bound_scalars(end_y, minimum)? != Equal;
    let top_inside = predicates.bound_scalars(high, maximum)? == Equal
        && predicates.bound_scalars(start_y, maximum)? != Equal
        && predicates.bound_scalars(end_y, maximum)? != Equal;

    let clockwise = matches!(direction, ArcDirection::Clockwise);
    let start_x = Start.coordinate(fragment, 0)?;
    let mut right = match predicates.bound_scalars(start_x, (&QuadraticRef::rational(circle.h)).into())? {
        Less => false,
        Greater => true,
        // 逆时针离开上极点向左，下极点向右；顺时针取反。
        Equal => (predicates.bound_scalars(start_y, (&QuadraticRef::rational(circle.k)).into())? == Less) ^ clockwise,
    };
    // 圆的逆时针切向纵分量为 x−h。因此第一处极点由起始支的升降唯一决定。
    let mut cuts = [(Negative, bottom_inside), (Positive, top_inside)];
    if right ^ clockwise { cuts.swap(0, 1); }
    let mut branches = [None; 3];
    let mut from = Start;
    let mut next = 0;
    for to in cuts.into_iter().filter_map(|(branch, cut)| cut.then_some(Pole(branch)))
        .chain(core::iter::once(End))
    {
        let side = if right { Positive } else { Negative };
        branches[next] = Some(piece(fragment, from, to, Some(side), predicates)?);
        from = to;
        next += 1;
        right = !right;
    }
    Ok(branches)
}

fn piece(fragment: PrimitiveFragment<'_, '_, '_>, a: HorizontalPoint, b: HorizontalPoint,
    circle_side: Option<QuadraticBranch>, predicates: &mut SupportPredicates<'_, '_>) -> Result<MonotoneBranch>
{
    match predicates.bound_scalars(a.coordinate(fragment, 1)?, b.coordinate(fragment, 1)?)? {
        Less => Ok(MonotoneBranch::Crossing { low: a, high: b, circle_side }),
        Greater => Ok(MonotoneBranch::Crossing { low: b, high: a, circle_side }),
        Equal if circle_side.is_none() => Ok(MonotoneBranch::Horizontal),
        Equal => Err(invalid()),
    }
}
