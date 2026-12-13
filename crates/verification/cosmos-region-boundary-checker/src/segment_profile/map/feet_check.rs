//! 足点证据独立核验。弧用正横轴为切口的极角全序，保留原始端点身份。

use super::{coordinate::Projection, result::ClearanceSupport};
use crate::error::require;
use core::cmp::Ordering::{self, Equal, Greater, Less};
use cosmos_foundation::Result;
use cosmos_intersection::ArcDirection;
use cosmos_region_boundary::ClearanceFootKind::{self, *};
use cosmos_support_checker::DirectedFragment;

type P = [i32; 2];
type V = [i64; 2];

/// @brief 以原支撑核对全部最近足点的类别。仅信任已校验位置的点积判号。
/// @pre target 已按输入合同验证。投影只借本次独占工作区。
/// @post 少报并列、将整族截为有限子集、端点身份错误均拒绝，比较失败不产生结论。
/// @complexity 固定次数的方向导数、坐标和极角比较，常数辅助存储。
pub(super) fn verify(
    target: ClearanceSupport, kind: ClearanceFootKind, sign: &mut Projection<'_>,
) -> Result<()> {
    match target {
        ClearanceSupport::Point(_) => require(kind == Point),
        ClearanceSupport::Fragment(DirectedFragment::Segment { start, end }) => {
            // 左右端沿段内方向的距离平方导数，负号意味着沿该方向严格变近。
            let at_start = sign(start, vector(start, end))?;
            let at_end = sign(end, vector(end, start))?;
            require(match kind {
                Start => at_start != Less && at_end == Less,
                End => at_end != Less && at_start == Less,
                SegmentInterior => at_start == Less && at_end == Less,
                _ => false,
            })
        }
        ClearanceSupport::Circle { center, .. } => {
            let d = coordinates([center.x(), center.y()], sign)?;
            require(if d == [Equal; 2] { kind == WholeSupport } else { kind == Radial })
        }
        ClearanceSupport::Fragment(DirectedFragment::Arc { start, end, center, direction }) => {
            let d = coordinates(center, sign)?;
            if d == [Equal; 2] { return require(kind == WholeSupport); }
            let (a, b) = (vector(start, center), vector(end, center));
            let half = lower(d);
            let x = ray_order(center, half, a, sign)?;
            let y = ray_order(center, half, b, sign)?;
            if x == Equal { return require(kind == Start); }
            if y == Equal { return require(kind == End); }
            let (begin, finish, lo, hi) = match direction {
                ArcDirection::Counterclockwise => (a, b, x, y),
                ArcDirection::Clockwise => (b, a, y, x),
            };
            let wrap = later(begin, finish);
            let interior = if wrap { lo == Greater || hi == Less } else { lo == Greater && hi == Less };
            if interior { return require(kind == Radial); }
            // 同圆两端半径相同，比较朝原终点和起点的半径投影差。
            let difference = sign(center, vector(end, start))?;
            require(matches!((kind, difference), (Start, Less) | (End, Greater) | (BothEndpoints, Equal)))
        }
    }
}

fn vector(p: P, o: P) -> V { [0, 1].map(|i| i64::from(p[i]) - i64::from(o[i])) }

fn coordinates(o: P, sign: &mut Projection<'_>) -> Result<[Ordering; 2]> {
    Ok([sign(o, [1,0])?, sign(o, [0,1])?])
}

// 极角 [0,π) 在前，[π,2π) 在后。零向量已排除，同半内共线即同向。
fn lower([x, y]: [Ordering; 2]) -> bool { y == Less || y == Equal && x == Less }

fn half(v: V) -> bool { lower(v.map(|x| x.cmp(&0))) }

fn later(a: V, b: V) -> bool {
    match half(a).cmp(&half(b)) {
        Equal => i128::from(a[1])*i128::from(b[0]) > i128::from(a[0])*i128::from(b[1]),
        order => order == Greater,
    }
}

fn ray_order(o: P, lower_half: bool, v: V, sign: &mut Projection<'_>) -> Result<Ordering> {
    match lower_half.cmp(&half(v)) {
        Equal => sign(o, [-v[1], v[0]]),
        order => Ok(order),
    }
}
