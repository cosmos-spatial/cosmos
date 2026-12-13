//! 在完整一周上核对目标方向，按原行程的半角真值比较两个点的投影。

use super::super::{ClearancePoint, ClearanceSupport, map::feet};
use super::super::circular_nearest::directions::{Frame, V, dot};
use crate::arc_profile::ArcClearanceParameter as Time;
use crate::error::{rejected, require};
use core::cmp::Ordering::{self,Equal,Greater,Less};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::ArcDirection::Counterclockwise;
use cosmos_pointset_checker::{Point, RawPoint32};
use cosmos_region_boundary::arc_profile::{CircleTraversal, CircularSource, Exact, Root};
use cosmos_support_checker::DirectedFragment;

/// @brief 用同一起点、圆心和方向的完整一周核验参考射线，即使它超出了普通弧。
/// @pre 圆行程输入已验，v 为非零的参考点减圆心。图号及图内范围仍须独立确认。
/// @post 指向同一条射线且时刻唯一。出发方向固定用零，后图开端和一周返回均拒绝。
/// @complexity 常数次实值比较与投影判号，顺序复用同一受控工作区。
pub(in crate::segment_profile) fn verify_ray(
    path: CircularSource, frame: Frame, h: Point, v: V, t: Time,
    words: &mut [u32], cancel: CancellationToken<'_>,
) -> Result<()> {
    require(t.chart < 4)?;
    let mut work = Exact::new(words,cancel);
    let low = work.compare(t.root,Root::ratio(0,1))?;
    let high = work.compare(t.root,Root::ratio(1,1))?;
    require(low == Greater || low == Equal && t.chart == 0)?;
    require(high == Less || high == Equal && t.chart < 3)?;
    let point = |[x,y]: [i32;2]| Point::try_from_i32(RawPoint32::new(x,y));
    let lap = match path {
        CircularSource::Traversal(lap) => lap,
        CircularSource::Arc(DirectedFragment::Arc { center,start,direction,.. }) => {
            CircleTraversal { center:point(center)?, start:point(start)?, direction }
        }
        _ => return Err(rejected()),
    };
    let source = ClearancePoint::on_circular(CircularSource::Traversal(lap),t);
    feet::on_ray(source,ClearanceSupport::Point(h),frame.center,v,words,cancel)?;
    Ok(())
}

/// @brief 按距离从小到大比较两个已验时刻。首尾同位时仍保留两个时刻。
/// @pre 参数严格按行程递增，在同一普通弧或同一周内，参考方向 v 非零。
/// @post 正弦半差除一周首尾外为正。按中间角的投影差判别，代数等号原样返回。
/// @complexity 两底根、两外根的固定规模判号，无动态申请，不使用浮点角度。
pub(super) fn distance(
    frame: Frame, v: V, left: Time, right: Time, work: &mut Exact<'_, '_>,
) -> Result<Ordering> {
    if left.chart == 0 && right.chart == 3
        && work.compare(left.root,Root::ratio(0,1))? == Equal
        && work.compare(right.root,Root::ratio(1,1))? == Equal {
        return Ok(Equal);
    }
    let [u,w] = frame.start;
    let axis = if matches!(frame.direction,Counterclockwise) { [-w,u] } else { [w,-u] };
    let (x,y) = (dot(frame.start,v),dot(axis,v));
    // 旋转 (图号和)π/4。奇数时一起乘正数 √2，避免引入新底根。
    let (c,s): (i128,i128) = match left.chart+right.chart {
        0 => (1,0), 1 => (1,1), 2 => (0,1), 3 => (-1,1),
        4 => (-1,0), 5 => (-1,-1), 6 => (0,-1),
        _ => return Err(rejected()),
    };
    // 投影越大，距离越小。
    Ok(work.bilinear(left.root,right.root,x*s-y*c,x*c+y*s)?.reverse())
}
