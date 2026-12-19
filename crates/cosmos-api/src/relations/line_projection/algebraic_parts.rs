//! 代数普通交、普通内缩以及余部沿用一条精确投影路径。原报告及各分项都只读。
use super::{AlgebraicProjection, CancellationToken, LineProjectionCost, LineProjectionFrame, Result};
use crate::{
    AlgebraicDistanceGeometry as Geometry, AlgebraicInset, AlgebraicOrdinaryIntersection,
    AlgebraicWireIntersection, ConvexInset, ErosionCurves, ErosionPoints,
};
use core::mem::size_of;
use cosmos_region_boundary_checker::{self as region, algebraic_projection_ops};

type Measured = (AlgebraicProjection, LineProjectionCost);

// 按 SDK 本体移交后，底层按实际成员重计。若增加报告字段、包装或填充，必须补回差额。
const _: () = {
    let area = size_of::<region::PublishedAlgebraicRegion>();
    let curves = size_of::<region::PublishedErosionCurves>();
    let points = size_of::<region::PublishedErosionPoints>();
    assert!(size_of::<ErosionCurves>() == curves);
    assert!(size_of::<ErosionPoints>() == points);
    assert!(size_of::<AlgebraicWireIntersection>() == curves + points);
    assert!(size_of::<AlgebraicOrdinaryIntersection>() == area + curves + points);
    assert!(size_of::<AlgebraicInset>() == area + curves + points);
};

pub(crate) fn project_parts(
    value: Geometry<'_>, frame: LineProjectionFrame<'_>, outer: u64, cancel: CancellationToken<'_>,
) -> Result<Measured> {
    let control = size_of::<(
        [Geometry<'_>;4], [LineProjectionFrame<'_>;4], [CancellationToken<'_>;4],
        [Result<AlgebraicProjection>;3], [Result<Measured>;4],
    )>();
    let fixed = crate::bridge::with_control(outer,control)?;
    // 先识别枚举，转成内部源后已无法区分裸点线和整个内缩结果。
    // 面积的本体会在借用区间内重计。其余变体按值复制，原枚举均仍由本层覆盖。
    let outer = match value {
        Geometry::ConvexInset(ConvexInset::Area(v)) => {
            const WRAPPER: usize = size_of::<ConvexInset>() - size_of::<region::PublishedAlgebraicRegion>();
            let fixed = crate::bridge::with_control(fixed,WRAPPER)?;
            return region::project_published_algebraic_region(&v.0,frame,cancel,fixed);
        }
        Geometry::ConvexInset(_) => crate::bridge::with_control(fixed,size_of::<ConvexInset>())?,
        _ => fixed,
    };
    algebraic_projection_ops::project_parts(value.source(),frame,cancel,outer)
}

// 同一组 SDK 借用方法。变体由具体接收者确定，不允许将无关的距离操作数作为投影输入。
macro_rules! projection {
    ($owner:ty, $variant:ident) => {
        impl $owner {
            /// @brief 正交投影全部所含维度。对二维材料取真边界的像，闭曲段和孤点各自参与。
            /// @pre 有理锚和方向规范且方向非零，空集也核验帧。
            /// @post 交叠或相接的闭区间合并。未被覆盖的孤点保留。结果自持，原对象仍可用。
            /// @complexity N 为实际读取的边界片、余曲与点的总数，O(N log(N+1)) 次比较，
            /// 另计精确位长、消元和局部表达式容量。
            /// @thread_safety 同步只读。预算不足或取消时不交付部分结果。
            pub fn project_onto_line(&self, frame: LineProjectionFrame<'_>) -> Result<AlgebraicProjection> {
                self.project_onto_line_with_cancel(frame,CancellationToken::empty())
            }

            /// 可取消的完整投影。原报告无拆分或所有权移交。
            pub fn project_onto_line_with_cancel(
                &self, frame: LineProjectionFrame<'_>, cancel: CancellationToken<'_>,
            ) -> Result<AlgebraicProjection> {
                self.project_onto_line_with_cost(frame,cancel).map(|v| v.0)
            }

            /// 同时给出受控峰值、借用及结果分配。孤点不计入 projected_edge_count。
            pub fn project_onto_line_with_cost(
                &self, frame: LineProjectionFrame<'_>, cancel: CancellationToken<'_>,
            ) -> Result<(AlgebraicProjection,LineProjectionCost)> {
                project_parts(Geometry::$variant(self),frame,0,cancel)
            }
        }
    };
}

projection!(AlgebraicOrdinaryIntersection, OrdinaryIntersection);
projection!(AlgebraicWireIntersection, WireIntersection);
projection!(AlgebraicInset, Inset);
projection!(ConvexInset, ConvexInset);
projection!(ErosionCurves, Curves);
projection!(ErosionPoints, IsolatedPoints);
