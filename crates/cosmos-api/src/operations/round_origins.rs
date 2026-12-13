//! 两批闭材料的完整普通交，以及余线和孤点上的左右原始出现。
use crate::{AlgebraicOrdinaryIntersection, CancellationToken, RegionIntersectionDimension, Result, RoundSupport};
use core::mem::size_of;
use cosmos_region_boundary_checker::PublishedRoundIntersectionTrace;
pub use cosmos_region_boundary_checker::{RoundIntersectionCurve, RoundIntersectionPoint};

/// 每处低维接触的原号与相应几何共同持有。来源限定为同一次查询的两个输入切片。
pub struct RoundIntersectionTrace(pub(crate) PublishedRoundIntersectionTrace);

impl RoundIntersectionTrace {
    /// 最高维包括共同面积。即使最高维是面积，也可从其他位置取得余线和孤点。
    pub fn dimension(&self) -> RegionIntersectionDimension {
        use RegionIntersectionDimension::{Area,Curve,Empty,Point};
        if self.0.intersection().area.piece_count() > 0 { Area }
        else if self.curve_count() != 0 { Curve }
        else if self.point_count() != 0 { Point }
        else { Empty }
    }

    pub fn curve_count(&self) -> usize { self.0.intersection().curves.len() }
    pub fn point_count(&self) -> usize { self.0.intersection().points.len() }

    /// 第 i 条余线及覆盖整个开部的原料。只碰端点的原料不进入该行，越界返回 None。
    pub fn curve(&self, i: usize) -> Option<RoundIntersectionCurve<'_>> { self.0.curve(i) }

    /// 第 i 个孤点及双方所有包含该点的原料。按精确坐标字典序，越界返回 None。
    pub fn point(&self, i: usize) -> Option<RoundIntersectionPoint<'_>> { self.0.point(i) }

    /// 释放目录并移出完整普通交，面积、曲段和点依旧可以分别使用和释放。
    pub fn into_intersection(self) -> AlgebraicOrdinaryIntersection {
        AlgebraicOrdinaryIntersection::from_published(self.0.into_intersection())
    }
}

/// @brief 在同一次普通交中追溯低维接触来源。左右原号分别从零开始。
/// @pre 输入和首错原号同 [crate::intersect_round_supports_ordinary]。跳过零宽材料，校验所有支撑。
/// @post 每行两份原号表的笛卡尔积为该处全部来源对。共同面积内不另列低维接触。
/// @complexity 除普通交外，按实际顶点、原子和经过线性处理，相关经过排序，不展开来源对。
/// @thread_safety 只读借用输入至调用返回。结果自持，容量不足、核验失败或取消无部分交付。
pub fn trace_round_intersection(
    left: &[RoundSupport], right: &[RoundSupport],
) -> Result<RoundIntersectionTrace> {
    trace_round_intersection_with_cancel(left,right,CancellationToken::empty())
}

/// 可取消的两批普通交来源查询。几何和原号目录共同接受最终取消裁决。
pub fn trace_round_intersection_with_cancel(
    left: &[RoundSupport], right: &[RoundSupport], cancel: CancellationToken<'_>,
) -> Result<RoundIntersectionTrace> {
    trace_with_outer([left, right], cancel, 0)
}

/// 与 C 入口共用完整普通交、目录和取消裁决。outer 保留上层未移交的工作集。
pub(crate) fn trace_with_outer(
    input: [&[RoundSupport]; 2], cancel: CancellationToken<'_>, outer: u64,
) -> Result<RoundIntersectionTrace> {
    let control = size_of::<(
        [[&[RoundSupport];2];4], [CancellationToken<'_>;4], [Result<RoundIntersectionTrace>;4],
        [Result<PublishedRoundIntersectionTrace>;4], [u64;4],
    )>();
    let outer = crate::bridge::with_control(outer, control)?;
    cosmos_region_boundary_checker::trace_round_batches_intersection(input, cancel, outer)
        .map(RoundIntersectionTrace)
}
