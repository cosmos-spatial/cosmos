use crate::{
    FragmentIntersectionPoint, RationalCircleInput, event_merge::compare::Comparison,
    segment_order::scalar,
};
use cosmos_foundation::Result;
use cosmos_numeric::QuadraticRef;
use core::cmp::Ordering;

/// @brief 按原子弧逆时针遍历次序返回严格位于弧内的水平极值分支。
/// @pre 两端点不同且都在给定圆上；该原子弧沿逆时针从起点到终点。
/// 圆周从右极值开始分为右极值、上半开弧、左极值、下半开弧四段。不同段间
/// 用循环段距即可判断；同一开半弧内须用精确周序区分短区间及绕行的长区间。
/// 两端的极值已由事件顶点表示；本函数只加入开区间。O(L³) 时间，O(L) 位工作区。
pub(super) fn interior_extrema(
    [start, end]: [FragmentIntersectionPoint<'_, '_, '_, '_, '_>; 2],
    circle: RationalCircleInput<'_, '_, '_>,
    cmp: &mut Comparison<'_, '_>,
) -> Result<[Option<bool>; 2]> {
    let first = sector(&start, circle, cmp)?;
    let last = sector(&end, circle, cmp)?;
    let distance = |to| (to + 4 - first) % 4;
    let mut span = distance(last);
    if first == last && cmp.points(start, end, Some(circle))? == Ordering::Greater {
        span = 4;
    }
    let axes = if first < 2 { [2, 0] } else { [0, 2] };
    Ok(axes.map(|axis| {
        let delta = distance(axis);
        (delta != 0 && delta < span).then_some(axis == 0)
    }))
}

fn sector(
    point: &FragmentIntersectionPoint<'_, '_, '_, '_, '_>,
    circle: RationalCircleInput<'_, '_, '_>,
    cmp: &mut Comparison<'_, '_>,
) -> Result<u8> {
    cmp.with_point(point, |point, cmp| {
        let y = scalar(point.y, &QuadraticRef::rational(circle.k), cmp.workspace, cmp.capacity, cmp.cancel)?;
        Ok(match y {
            Ordering::Greater => 1,
            Ordering::Less => 3,
            Ordering::Equal => {
                let x = scalar(point.x, &QuadraticRef::rational(circle.h), cmp.workspace, cmp.capacity, cmp.cancel)?;
                if x == Ordering::Greater { 0 } else { 2 }
            }
        })
    })
}
