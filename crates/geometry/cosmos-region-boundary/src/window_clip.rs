//! 精确水平截线与单个上帽的局部构造。消费方独立验证来源、覆盖和成品编号。

mod rational;
mod candidate;
mod carrier;
mod records;
mod source;

pub use rational::ClipRational;
pub use candidate::{WindowPlan, plan_window_clip};
pub use carrier::WindowCarrier;
pub use records::{WindowCandidate, WindowCapSlot, WindowComponentRecord, WindowCounts, WindowEdgeRecord, WindowWalkRecord};
pub use source::{WindowInputEdge, WindowInputCounts, WindowRegionView};

use cosmos_numeric::QuadraticBranch::{self, Negative, Positive};

pub type ClipPoint = [ClipRational; 2];

/// 横截点的精确横坐标。完全平方根收为有理值。
#[derive(Clone, Copy)]
pub struct ClipX {
    pub center: ClipRational,
    pub radical: Option<(QuadraticBranch, ClipRational)>,
}

impl ClipX {
    pub fn rational(center: ClipRational) -> Self { Self { center, radical: None } }

    pub fn root(center: ClipRational, squared: ClipRational, branch: QuadraticBranch) -> Option<Self> {
        let Some(root) = squared.square_root() else {
            return (squared > ClipRational::ZERO).then_some(Self { center, radical: Some((branch, squared)) });
        };
        Some(Self::rational(match branch {
            Negative => center.sub(root)?,
            Positive => center.add(root)?,
        }))
    }
}

/// @brief 构造逆时针上半圆与水平线的左右真交点。
/// @param diameter 已检圆弧依遍历方向的右、左端点。坐标沿用输入单位。
/// @param circle 有理圆心横纵坐标及平方半径。
/// @param cut 截线高度，top 为窗口上边。调用方另证完整直径位于窗口两侧之间。
/// @pre 端点在同一解析圆且弧向为逆时针。弱接触和定宽不适用返回 None。
/// @complexity 固定宽度整数运算，额外空间 O(1)，无分配。
pub fn upper_arc_roots(
    [right, left]: [ClipPoint; 2], [cx, cy, r2]: [ClipRational; 3],
    cut: ClipRational, top: ClipRational,
) -> Option<[ClipX; 2]> {
    if !(left[0] < cx && cx < right[0] && left[1] == cy && right[1] == cy && cy < cut && cut < top) {
        return None;
    }
    if top.sub(cy)?.square()? <= r2 { return None; }
    let squared = r2.sub(cut.sub(cy)?.square()?)?;
    if squared <= ClipRational::ZERO { return None; }
    Some([ClipX::root(cx, squared, Negative)?, ClipX::root(cx, squared, Positive)?])
}

/// @brief 构造一条有理直线段在严格跨越截线时的有理交点。
/// @pre 从低端与高端借精确坐标，跨越贴边、端点接触或超出定宽返回 None。
/// @complexity 固定宽度整数运算，额外空间 O(1)，无分配。
pub fn segment_root(low: ClipPoint, high: ClipPoint, cut: ClipRational) -> Option<ClipX> {
    if !(low[1] < cut && cut < high[1]) { return None; }
    let ratio = cut.sub(low[1])?.div(high[1].sub(low[1])?)?;
    Some(ClipX::rational(low[0].add(high[0].sub(low[0])?.mul(ratio)?)?))
}
