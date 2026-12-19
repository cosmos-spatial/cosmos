//! 凸内缩交付的独立点和闭线段。按值传递，全部坐标均在控制对象内。
use super::{entry, PublishedAlgebraicProjection as Projection, super::AlgebraicDistanceSource as Source};
use crate::{AlgebraicClosedSegment, AlgebraicPoint, LineProjectionCost, LineProjectionFrame};
use core::mem::size_of;
use cosmos_foundation::{CancellationToken, Result};

macro_rules! compact_projection {
    ($value:ty, $kind:ident) => {
        impl $value {
            /// @brief 将精确点或闭线段正交投影到有理直线 O+t d。
            /// @pre 锚与方向为规范有理数，方向非零。
            /// @post 返回一个自持闭区间。点及垂直于方向的线段均投成单点。
            /// @complexity 常数次精确运算，另计位长、根式消元及输出字数。
            /// @thread_safety 按值同步调用，失败不交付部分结果。
            pub fn project_onto_line(self, frame: LineProjectionFrame<'_>) -> Result<Projection> {
                self.project_onto_line_with_cancel(frame,CancellationToken::empty())
            }

            /// 输入、构造、核验和提交阶段均观察取消状态。
            pub fn project_onto_line_with_cancel(
                self, frame: LineProjectionFrame<'_>, cancel: CancellationToken<'_>,
            ) -> Result<Projection> {
                self.project_onto_line_with_cost(frame,cancel).map(|v| v.0)
            }

            /// 给出借用、受控峰值和结果分配。线段即使投成单点，也计一条实际源边。
            pub fn project_onto_line_with_cost(
                self, frame: LineProjectionFrame<'_>, cancel: CancellationToken<'_>,
            ) -> Result<(Projection,LineProjectionCost)> {
                let control = size_of::<(
                    [Self;4], [LineProjectionFrame<'_>;4], [CancellationToken<'_>;4],
                    [Result<Projection>;3], [Result<(Projection,LineProjectionCost)>;4],
                )>();
                entry::project_parts(Source::$kind(self),frame,cancel,control as u64)
            }
        }
    };
}

compact_projection!(AlgebraicPoint, Point);
compact_projection!(AlgebraicClosedSegment, Segment);
