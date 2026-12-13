//! 加宽支撑普通交的最高维。等号时公共点和达到最小距离的中心点对一一对应。

use super::distance::piece;
use crate::error::{cancel_at, observe_at, rejected, require};
use crate::round_segment_clearance::center_order;
use crate::segment_profile::{
    RoundSupport, RoutePiece, circular_nearest::{self, CircularSource},
};
use core::cmp::Ordering::{self, Equal, Greater, Less};
use cosmos_foundation::{CancellationToken, ErrorStage, Result};
use cosmos_pointset_checker::Point;
use cosmos_region_boundary::{
    RegionIntersectionDimension::{self as Dimension, Area, Curve, Empty},
    round_segment_clearance::{RoundSegment, compare_center_bound},
};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

pub(super) struct Work<'l, 'c> {
    circle: circular_nearest::Scratch<'l, 'c>,
    distances: Option<BudgetedScratch<'l, u32>>,
    ledger: &'l ResourceLedger,
    cancel: CancellationToken<'c>,
}

/// 只登记普通交判维专用控制。批次闭盒、数值区及缓冲控制由入口共用账目登记。
pub(super) fn controls() -> u64 {
    core::mem::size_of::<(
        [Work<'_, '_>; 4], [RoutePiece; 12], [RoundSupport; 14], [i128; 44],
        [usize; 52], [u64; 16], [cosmos_foundation::Error; 14], [CancellationToken<'_>; 10],
    )>() as u64
}

impl<'l, 'c> Work<'l, 'c> {
    pub(super) fn new(ledger: &'l ResourceLedger, cancel: CancellationToken<'c>) -> Self {
        Self { circle: circular_nearest::Scratch::new(ledger, cancel), distances: None, ledger, cancel }
    }

    /// @brief 中心距严格小于半径和时有公共开盘，严格大于时分离。
    /// @pre 两支撑已校验，直径为正。工作区顺序复用，不保留任何原行程的表达式编号。
    /// @post 等号时每个公共点恰分割一个最小中心点对。无穷多个点对等价于
    /// 至少一个投影含非零曲段，交集位于正等距线上，最高维至多为一。
    /// @complexity 点段用固定宽整数。含圆时至多两次独占暂存的圆行程求解。
    pub(super) fn classify(&mut self, [a, b]: [RoundSupport; 2]) -> Result<Dimension> {
        observe_at(self.cancel, ErrorStage::CandidateValidation)?;
        require(a.diameter_nm > 0 && b.diameter_nm > 0)?;
        let left = piece(a.support)?;
        let right = piece(b.support)?;
        let (source, target, widths, reverse) = match (circle(left), circle(right)) {
            (Some(path), other) => (path, b, [a.diameter_nm, b.diameter_nm], other),
            (None, Some(path)) => (path, a, [b.diameter_nm, a.diameter_nm], None),
            (None, None) => {
                let (RoutePiece::Line(u), RoutePiece::Line(v)) = (left, right) else { return Err(rejected()); };
                return straight(u, v, a.diameter_nm, b.diameter_nm);
            }
        };
        match self.projection(source, target, widths)? {
            (Greater, _) => Ok(Empty),
            (Less, _) => Ok(Area),
            (Equal, true) => Ok(Curve),
            (Equal, false) => {
                // 给定圆上点，闭直段或点只可能有一个最近足点。若目标也是圆弧，
                // 源上的孤立位置可能正好是目标圆心，必须再检查另一侧的全部最近位置。
                if let Some(path) = reverse {
                    let (order, family) = self.projection(path, a, [widths[1], widths[0]])?;
                    require(order == Equal)?;
                    if family { return Ok(Curve); }
                }
                Ok(Dimension::Point)
            }
        }
    }

    fn projection(
        &mut self, source: CircularSource, target: RoundSupport, widths: [u32; 2],
    ) -> Result<(Ordering, bool)> {
        circular_nearest::contact_order(
            source, target.support, widths, &mut self.circle, &mut self.distances, self.ledger, self.cancel,
        ).map_err(cancel_at(ErrorStage::CandidateValidation))
    }
}

fn circle(piece: RoutePiece) -> Option<CircularSource> {
    match piece {
        RoutePiece::Line(_) => None,
        RoutePiece::Arc(arc) => Some(CircularSource::Arc(arc)),
        RoutePiece::Circle(path) => Some(CircularSource::Traversal(path)),
    }
}

/// 原中心段与独立差集在截断前必须同号。点视为零长段。
fn straight(u: [Point; 2], v: [Point; 2], a: u32, b: u32) -> Result<Dimension> {
    let pair = [RoundSegment { center: u, diameter_nm: a }, RoundSegment { center: v, diameter_nm: b }];
    let order = compare_center_bound(u, a, v, b, 0).ok_or_else(rejected)?;
    require(center_order(pair, 0) == Some(order))?;
    Ok(match order {
        Greater => Empty,
        Less => Area,
        Equal if parallel_interval(u, v) => Curve,
        Equal => Dimension::Point,
    })
}

/// 非平行时参数差映射可逆，距离平方严格凸。平行时沿第一段方向的公共投影
/// 有正长度才有无穷多个最小对。P0 差分不超过 2×10⁹，叉积及点积绝对值不超过 8×10¹⁸。
fn parallel_interval([a, b]: [Point; 2], [c, d]: [Point; 2]) -> bool {
    if a == b || c == d { return false; }
    let delta = |x: Point, y: Point| [
        i128::from(x.x()) - i128::from(y.x()), i128::from(x.y()) - i128::from(y.y()),
    ];
    let [u, v] = delta(b, a);
    let [s, t] = delta(d, c);
    if u * t != v * s { return false; }
    let project = |p| {
        let [x, y] = delta(p, a);
        x * u + y * v
    };
    let (x, y) = (project(c), project(d));
    x.min(y).max(0) < x.max(y).min(project(b))
}
