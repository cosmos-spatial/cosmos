//! 生成点到单个闭支撑的最近足点分类。弧向归属由起止半平面的交或并给出。

use crate::{ClearanceFootKind::{self, *}, ClearanceSupport};
use core::cmp::Ordering::{self, Equal, Greater, Less};
use cosmos_foundation::Result;
use cosmos_intersection::ArcDirection;
use cosmos_support_checker::DirectedFragment;

type P = [i32; 2];
type V = [i64; 2];

fn delta(a: P, b: P) -> V { [0, 1].map(|i| i64::from(a[i]) - i64::from(b[i])) }
fn normal([x,y]: V) -> V { [-y,x] }

/// @brief 给定已校验目标，用 sign((P−O)·D) 选择最近足点的精确表达式。
/// @pre 查询位置 P 固定，比较回调不保留借用，错误及取消直接返回。
/// @post 仅给候选类别。端点与径向足点重合时只取原端点身份。
/// @complexity 固定次数的精确判号，无动态暂存，无离散化。
pub fn select(
    target: ClearanceSupport, mut sign: impl FnMut(P, V) -> Result<Ordering>,
) -> Result<ClearanceFootKind> {
    match target {
        ClearanceSupport::Point(_) => Ok(Point),
        ClearanceSupport::Fragment(DirectedFragment::Segment { start, end }) => {
            let d = delta(end, start);
            if sign(start, d)? != Greater { return Ok(Start); }
            if sign(end, d)? != Less { return Ok(End); }
            Ok(SegmentInterior)
        }
        ClearanceSupport::Circle { center, through } => {
            let o = [center.x(), center.y()];
            let a = delta([through.x(), through.y()], o);
            if sign(o, a)? == Equal && sign(o, normal(a))? == Equal { Ok(WholeSupport) }
            else { Ok(Radial) }
        }
        ClearanceSupport::Fragment(DirectedFragment::Arc { start, end, center, direction }) => {
            let (a, b) = (delta(start, center), delta(end, center));
            let f = sign(center, normal(a))?;
            if f == Equal {
                match sign(center, a)? {
                    Equal => return Ok(WholeSupport),
                    Greater => return Ok(Start),
                    Less => {}
                }
            }
            let g = sign(center, normal(b))?.reverse();
            if g == Equal && sign(center, b)? == Greater { return Ok(End); }
            let cross = i128::from(a[0])*i128::from(b[1]) - i128::from(a[1])*i128::from(b[0]);
            let (f, g, turn) = match direction {
                ArcDirection::Counterclockwise => (f, g, cross),
                ArcDirection::Clockwise => (f.reverse(), g.reverse(), -cross),
            };
            let inside = if turn < 0 { f != Less || g != Less } else { f != Less && g != Less };
            if inside { return Ok(Radial); }
            Ok(match sign(center, delta(start, end))? {
                Greater => Start,
                Less => End,
                Equal => BothEndpoints,
            })
        }
    }
}
