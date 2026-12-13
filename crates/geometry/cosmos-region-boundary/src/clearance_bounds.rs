//! 只为净距恒值判断提供包含盒。圆弧允许越出输入窗，使用完整支撑圆的外包。
//! 未得到严格结论时仍需精确求解。盒重叠不能证明两个支撑相交。

use crate::{ClearanceSupport, arc_profile::CircularSource};
use core::cmp::Ordering::{self, Greater, Less};
use cosmos_pointset::Point;
use cosmos_support_checker::DirectedFragment;

/// 整纳米闭盒的候选证据。调用方须以原始支撑另行检查包含关系。
#[derive(Clone, Copy)]
pub struct Bounds {
    pub low: [i64; 2],
    pub high: [i64; 2],
}

fn xy(p: Point) -> [i64; 2] { [i64::from(p.x()), i64::from(p.y())] }

fn segment(a: [i64; 2], b: [i64; 2]) -> Bounds {
    Bounds {
        low: [0, 1].map(|i| a[i].min(b[i])),
        high: [0, 1].map(|i| a[i].max(b[i])),
    }
}

fn circle(o: [i64; 2], p: [i64; 2]) -> Bounds {
    let [a, b] = [0, 1].map(|i| i128::from(o[i] - p[i]));
    let r2 = a*a + b*b;
    let r = r2.isqrt();
    // 即使输入为原始 i32，√2×(2^32−1) 向上取整仍小于 2^33。
    let extent = r as i64 + i64::from(r*r != r2);
    Bounds { low: o.map(|x| x - extent), high: o.map(|x| x + extent) }
}

fn fragment(f: DirectedFragment) -> (Bounds, [i64; 2]) {
    match f {
        DirectedFragment::Segment { start, end } => {
            let p = start.map(i64::from);
            (segment(p, end.map(i64::from)), p)
        }
        DirectedFragment::Arc { start, center, .. } => {
            let p = start.map(i64::from);
            (circle(center.map(i64::from), p), p)
        }
    }
}

fn target_and_point(target: ClearanceSupport) -> (Bounds, [i64; 2]) {
    match target {
        ClearanceSupport::Point(p) => (segment(xy(p), xy(p)), xy(p)),
        ClearanceSupport::Fragment(f) => fragment(f),
        ClearanceSupport::Circle { center, through } => (circle(xy(center), xy(through)), xy(through)),
    }
}

impl Bounds {
    /// 外包原目标，圆弧含整个支撑圆。阈值扩张由调用方另计。
    pub fn support(target: ClearanceSupport) -> Self { target_and_point(target).0 }
    /// 整段含静止路径，线性插值不越出端点的逐轴范围。
    pub fn line([a, b]: [Point; 2]) -> Self { segment(xy(a), xy(b)) }

    /// 有向弧与整周共用完整支撑圆，圆周超出输入窗的部分仍参与证明。
    pub fn circular(source: CircularSource) -> Self {
        match source {
            CircularSource::Arc(arc) => fragment(arc).0,
            CircularSource::Traversal(path) => circle(xy(path.center), xy(path.start)),
        }
    }

    /// @brief 用两盒下界与单一真实支撑点的上界分别尝试证明全程远离或接近。
    /// @pre 源盒已经与原行程绑定，目标已校验。所有距离使用同一整纳米单位。
    /// @post 只给严格三态候选和目标盒。不确定（包括界上等号）返回 None。
    /// @complexity 每对常数时间和空间，纯整数运算，调用间不共享存储。
    pub fn classify(self, target: ClearanceSupport, threshold: u32) -> Option<(Bounds, Ordering)> {
        self.classify_squared(target,u64::from(threshold).pow(2))
    }

    /// 对真实支撑点对给出的平方上界直接比较，避免对非完全平方数另取整。
    /// 仍只产生严格候选。上界本身和盒覆盖须由检查端从原支撑核验。
    pub fn classify_squared(self, target: ClearanceSupport, square: u64) -> Option<(Bounds, Ordering)> {
        let (other, point) = target_and_point(target);
        let (mut lower, mut upper) = (0i128, 0i128);
        for i in 0..2 {
            let (a, b) = (self.low[i], self.high[i]);
            if a > b || a < -4_000_000_000 || b > 4_000_000_000 { return None; }
            let gap = i128::from((other.low[i] - b).max(a - other.high[i]).max(0));
            let far = i128::from((point[i] - a).abs().max((point[i] - b).abs()));
            lower += gap * gap;
            upper += far * far;
        }
        let limit = i128::from(square);
        if lower > limit { Some((other, Greater)) }
        else if upper < limit { Some((other, Less)) }
        else { None }
    }
}
