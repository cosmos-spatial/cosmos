//! 闭材料与整条有理直线的实际交集。参数集与代数投影使用相同的结果表示。
use super::{AlgebraicProjection, CancellationToken, LineProjectionCost, LineProjectionFrame, Result};
use crate::{AlgebraicRegion, Region, RegionRef};
use core::mem::size_of;
use cosmos_region_boundary_checker::{self as region, algebraic_projection_ops};

type Measured = (AlgebraicProjection,LineProjectionCost);

const _: () = {
    assert!(size_of::<Region>() == size_of::<region::PublishedRegion>());
    assert!(size_of::<AlgebraicRegion>() == size_of::<region::PublishedAlgebraicRegion>());
};

pub(crate) fn section(
    material: RegionRef<'_>, frame: LineProjectionFrame<'_>, outer: u64, cancel: CancellationToken<'_>,
) -> Result<Measured> {
    let control = size_of::<(
        [RegionRef<'_>;5], [LineProjectionFrame<'_>;5], [CancellationToken<'_>;5],
        [Result<AlgebraicProjection>;4], [Result<Measured>;5],
    )>();
    algebraic_projection_ops::section(material.published(),frame,cancel,crate::bridge::with_control(outer,control)?)
}

macro_rules! section_methods {
    ($material:ty) => {
        impl $material {
            /// @brief 求所有使 O+t d 位于闭材料上的 t，包括共线真边和孤立相切。
            /// @pre 锚 O 和非零方向 d 为规范有理数。空区域也校验参数。
            /// @post 返回自持的极大闭区间和孤点，保留孔内空隙。普通区域也返回代数参数集。
            /// @complexity E 片、K 个真实事件，O(E+K log(K+1)) 次精确操作，另计位长和消元。
            /// @thread_safety 同步只读。容量、预算不足或取消时无部分结果。
            pub fn section_on_line(&self, frame: LineProjectionFrame<'_>) -> Result<AlgebraicProjection> {
                self.section_on_line_with_cancel(frame,CancellationToken::empty())
            }

            /// 帧校验、生成、独立核验及提交时观察取消。
            pub fn section_on_line_with_cancel(
                &self, frame: LineProjectionFrame<'_>, cancel: CancellationToken<'_>,
            ) -> Result<AlgebraicProjection> {
                self.section_on_line_with_cost(frame,cancel).map(|v| v.0)
            }

            /// 同时返回借用、峰值、结果分配和全部已检查的真边片数，包含孔边。
            pub fn section_on_line_with_cost(
                &self, frame: LineProjectionFrame<'_>, cancel: CancellationToken<'_>,
            ) -> Result<(AlgebraicProjection,LineProjectionCost)> {
                section(self.into(),frame,0,cancel)
            }
        }
    };
}

section_methods!(Region);
section_methods!(AlgebraicRegion);
