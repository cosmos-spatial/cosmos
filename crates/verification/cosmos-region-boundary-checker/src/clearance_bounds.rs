//! 直接用原始支撑检查包围证据。检查侧不求整数平方根，也不复用生成侧的间隙公式。

use crate::error::{rejected, require};
use core::cmp::Ordering::{self, Equal, Greater, Less};
use core::mem::size_of;
use cosmos_foundation::Result;
use cosmos_pointset_checker::Point;
use cosmos_region_boundary::{ClearanceSupport, arc_profile::CircularSource, clearance_bounds::Bounds};
use cosmos_support_checker::DirectedFragment;

/// 只在同一次已验证的路径调用内复用。外层按原目标位置检查每份见证。
#[derive(Clone, Copy)]
pub(crate) struct Source(Bounds);

pub(crate) const CONTROL: u64 = size_of::<(
    [Bounds; 16], [Result<Source>; 4], [Option<(Bounds, Ordering)>; 6],
    [ClearanceSupport; 12], [[i128; 2]; 24], [i128; 64], [i64; 48],
)>() as u64;

type Pair = [i128; 2];

fn xy(p: Point) -> Pair { [i128::from(p.x()), i128::from(p.y())] }

fn valid(b: Bounds) -> Result<()> {
    for i in 0..2 {
        require(-4_000_000_000 <= b.low[i] && b.low[i] <= b.high[i] && b.high[i] <= 4_000_000_000)?;
    }
    Ok(())
}

fn contains(b: Bounds, p: Pair) -> Result<()> {
    for i in 0..2 {
        require(i128::from(b.low[i]) <= p[i] && p[i] <= i128::from(b.high[i]))?;
    }
    Ok(())
}

// 先核对余量的符号，再平方。弧的长短或方向不会改变支撑圆的包含性。
fn contains_circle(b: Bounds, center: Pair, through: Pair) -> Result<()> {
    let radius2 = (center[0] - through[0]).pow(2) + (center[1] - through[1]).pow(2);
    require(radius2 > 0)?;
    for i in 0..2 {
        for slack in [center[i] - i128::from(b.low[i]), i128::from(b.high[i]) - center[i]] {
            require(slack >= 0 && slack * slack >= radius2)?;
        }
    }
    Ok(())
}

/// 支撑已经通过输入校验。返回的见证直接取自输入，禁止用圆心代替圆上的点。
fn support(b: Bounds, target: ClearanceSupport) -> Result<Pair> {
    valid(b)?;
    match target {
        ClearanceSupport::Point(p) => {
            contains(b, xy(p))?;
            Ok(xy(p))
        }
        ClearanceSupport::Fragment(DirectedFragment::Segment { start, end }) => {
            contains(b, start.map(i128::from))?;
            contains(b, end.map(i128::from))?;
            Ok(start.map(i128::from))
        }
        ClearanceSupport::Fragment(DirectedFragment::Arc { center, start, .. }) => {
            contains_circle(b, center.map(i128::from), start.map(i128::from))?;
            Ok(start.map(i128::from))
        }
        ClearanceSupport::Circle { center, through } => {
            contains_circle(b, xy(center), xy(through))?;
            Ok(xy(through))
        }
    }
}

/// 扩张还原后，从已验目标直接检查原盒，不依赖生成侧的半径取整。
pub(crate) fn verify_support_box(bounds: Bounds, target: ClearanceSupport) -> Result<()> {
    support(bounds, target).map(|_| ())
}

impl Source {
    pub(crate) fn line(path: [Point; 2]) -> Result<Self> {
        let b = Bounds::line(path);
        valid(b)?;
        for p in path { contains(b, xy(p))?; }
        Ok(Self(b))
    }

    pub(crate) fn circular(path: CircularSource) -> Result<Self> {
        let b = Bounds::circular(path);
        let backing = match path {
            CircularSource::Arc(f @ DirectedFragment::Arc { .. }) => ClearanceSupport::Fragment(f),
            CircularSource::Traversal(t) => ClearanceSupport::Circle { center: t.center, through: t.start },
            _ => return Err(rejected()),
        };
        support(b, backing)?;
        Ok(Self(b))
    }

    /// @brief 严格结论由支持域和阈值共同决定。只对无候选的情况返回 None。
    /// @pre 路径与本对象同源，目标通过输入验证。无跨调用保存或共享写入。
    /// @post 证据失真拒绝候选。等号及未知关系不得由此签发。
    /// @complexity 每目标常数空间和时间，倍距每轴至多 16×10⁹，平方和在 i128 内。
    pub(crate) fn classify(self, target: ClearanceSupport, threshold: u32) -> Result<Option<Ordering>> {
        let Some((b, order)) = self.0.classify(target, threshold) else { return Ok(None) };
        self.verify(target, threshold, b, order)?;
        Ok(Some(order))
    }

    /// 只向最近来源核销提供严格更远的候选。独立验证前不能据此排除。
    pub(crate) fn far_candidate(self, target: ClearanceSupport, square: u64) -> Option<Bounds> {
        match self.0.classify_squared(target,square) {
            Some((b,Greater)) => Some(b),
            _ => None,
        }
    }

    /// 待证盒必须包含原支撑，且其下界严格超过一组真实点对的平方距离。
    pub(crate) fn verify_far(self, target: ClearanceSupport, square: u64, b: Bounds) -> Result<()> {
        self.verify_squared(target,square,b,Greater)
    }

    fn verify(self, target: ClearanceSupport, threshold: u32, b: Bounds, order: Ordering) -> Result<()> {
        self.verify_squared(target,u64::from(threshold).pow(2),b,order)
    }

    fn verify_squared(self, target: ClearanceSupport, square: u64, b: Bounds, order: Ordering) -> Result<()> {
        let p = support(b, target)?;
        let mut sum = 0i128;
        for i in 0..2 {
            // 中心坐标加倍后不再出现分母。两区间中心距减半宽和给下界，
            // 到固定见证的中心距加源半宽给上界。各轴独立取极值。
            let center = i128::from(self.0.low[i]) + i128::from(self.0.high[i]);
            let width = i128::from(self.0.high[i]) - i128::from(self.0.low[i]);
            let distance = match order {
                Greater => {
                    let midpoint = i128::from(b.low[i]) + i128::from(b.high[i]);
                    let span = i128::from(b.high[i]) - i128::from(b.low[i]);
                    ((center - midpoint).abs() - width - span).max(0)
                }
                Less => (center - 2*p[i]).abs() + width,
                Equal => return Err(rejected()),
            };
            sum += distance * distance;
        }
        require(sum.cmp(&(4 * i128::from(square))) == order)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cosmos_foundation::ErrorCode;
    use cosmos_pointset_checker::RawPoint32;

    fn p(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x, y)).unwrap() }

    #[test]
    fn reject_false_coverage_large_fields_and_wrong_strict_direction() {
        let source = Source::line([p(0, 0), p(1, 0)]).unwrap();
        let circle = ClearanceSupport::Circle { center: p(10, 10), through: p(11, 11) };
        let (b, order) = source.0.classify(circle, 10).unwrap();
        assert_eq!(order, Greater);
        source.verify(circle, 10, b, order).unwrap();
        let reject = |bounds, sign| {
            let err = source.verify(circle, 10, bounds, sign).unwrap_err();
            assert_eq!(err.code, ErrorCode::CandidateRejected);
        };
        reject(b, Less);
        reject(b, Equal);
        // 半径 √2，不能把下端改成 9。负余量即使绝对值够长也必须拒绝。
        reject(Bounds { low: [9, 8], ..b }, order);
        reject(Bounds { low: [12, 8], ..b }, order);
        reject(Bounds { low: [i64::MIN, 8], ..b }, order);
        reject(Bounds { high: [7, 12], ..b }, order);
        let segment = ClearanceSupport::Fragment(DirectedFragment::Segment {
            start: [10, 10], end: [0, 0],
        });
        assert_eq!(source.verify(segment, 10, b, order).unwrap_err().code, ErrorCode::CandidateRejected);
    }

    #[test]
    fn neither_strict_bound_includes_equality_or_uses_a_circle_center_as_witness() {
        let origin = p(0, 0);
        let source = Source::line([origin; 2]).unwrap();
        let point = ClearanceSupport::Point(p(3, 4));
        let circle = ClearanceSupport::Circle { center: origin, through: p(3, 4) };
        assert_eq!(source.classify(point, 4).unwrap(), Some(Greater));
        assert_eq!(source.classify(point, 5).unwrap(), None);
        assert_eq!(source.classify(circle, 5).unwrap(), None);
        assert_eq!(source.classify(circle, 6).unwrap(), Some(Less));
        let b = Bounds { low: [-5; 2], high: [5; 2] };
        assert_eq!(source.verify(circle, 5, b, Less).unwrap_err().code, ErrorCode::CandidateRejected);
        let b = Bounds { low: [3, 4], high: [3, 4] };
        assert_eq!(source.verify(point, 5, b, Greater).unwrap_err().code, ErrorCode::CandidateRejected);
    }
}
