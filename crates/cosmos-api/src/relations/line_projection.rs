mod algebraic_parts;
mod section;
pub(crate) use section::section;
pub(crate) use algebraic_parts::project_parts;

use crate::{CancellationToken, Region, Result, WireSet};
use cosmos_region_boundary_checker::{project_published_region, project_published_wire};
use core::mem::size_of;

pub use cosmos_intersection::RationalInputLimbs as ProjectionRational;
pub use cosmos_region_boundary_checker::{
    LineProjectionCost, LineProjectionFrame, LineProjectionFrameView, ProjectedInterval, ProjectionGap,
    PublishedLineProjection as LineProjection, ProjectionMinimum, ProjectionWidthKind,
};

pub use cosmos_region_boundary_checker::{
    AlgebraicProjectedInterval, AlgebraicProjectedScalar, AlgebraicProjectionFrameView, AlgebraicProjectionGap,
    PublishedAlgebraicProjection as AlgebraicProjection,
};

impl crate::AlgebraicRegion {
    /// @brief 将含高次端点的闭材料正交投影到有理直线，参数按 O+t d 解释。
    /// @pre 锚和方向为规范有理数，方向非零。空区域仍核帧。
    /// @post 返回自持、按参数严格分离的闭区间。只按真值合并相接处，不折线化圆弧。
    /// @complexity E 个边界片，O(E log(E+1)) 次精确比较，空间按实际端点记录和根式运算计。
    /// @thread_safety 同步只读，失败不交付部分投影。
    pub fn project_onto_line(&self, frame: LineProjectionFrame<'_>) -> Result<AlgebraicProjection> {
        self.project_onto_line_with_cancel(frame,CancellationToken::empty())
    }

    /// 校验输入前、构造和核验期间及交付前观察取消。
    pub fn project_onto_line_with_cancel(
        &self, frame: LineProjectionFrame<'_>, cancel: CancellationToken<'_>,
    ) -> Result<AlgebraicProjection> {
        self.project_onto_line_with_cost(frame,cancel).map(|(p,_)| p)
    }

    /// 同时给出借用、受控峰值、冻结费用和实际参与的全部边界片数。
    pub fn project_onto_line_with_cost(
        &self, frame: LineProjectionFrame<'_>, cancel: CancellationToken<'_>,
    ) -> Result<(AlgebraicProjection, LineProjectionCost)> {
        let control = size_of::<(
            [&Self;4], [LineProjectionFrame<'_>;4], [CancellationToken<'_>;4],
            [Result<AlgebraicProjection>;3], [Result<(AlgebraicProjection, LineProjectionCost)>;4],
        )>() + size_of::<Self>() - size_of::<cosmos_region_boundary_checker::PublishedAlgebraicRegion>();
        cosmos_region_boundary_checker::project_published_algebraic_region(&self.0,frame,cancel,control as u64)
    }
}

impl Region {
    /// 将有限闭材料正交投影到有理直线。返回自持的精确闭区间集。
    /// 只处理已发布无界外部的实际右邻边。时间为 O(E log(E+1)) 次比较，E 是该成员数，
    /// 幅值工作另随精确分量位长变化。完整已发布输入借用计入受控工作集。
    pub fn project_onto_line(&self, frame: LineProjectionFrame<'_>) -> Result<LineProjection> {
        self.project_onto_line_with_cancel(frame, CancellationToken::empty())
    }

    /// 可取消的正交投影。错误或取消均清理本次暂存并且没有部分结果。
    pub fn project_onto_line_with_cancel(
        &self, frame: LineProjectionFrame<'_>, cancel: CancellationToken<'_>,
    ) -> Result<LineProjection> {
        self.project_onto_line_with_cost(frame, cancel).map(|(value, _)| value)
    }

    /// 同时返回本次完整调用的实际受控峰值和冻结费用。
    pub fn project_onto_line_with_cost(
        &self, frame: LineProjectionFrame<'_>, cancel: CancellationToken<'_>,
    ) -> Result<(LineProjection, LineProjectionCost)> {
        project_published_region(&self.0, frame, cancel, sdk_control())
    }
}

impl WireSet {
    /// 将全部已发布闭片段正交投影到有理直线，返回自持的精确闭区间集。
    /// 垂段可成为单点。未被其他闭段覆盖的单点在结果中保留。时间为 O(E log(E+1))
    /// 次比较，E 为实际边数，精确幅值运算另计。
    pub fn project_onto_line(&self, frame: LineProjectionFrame<'_>) -> Result<LineProjection> {
        self.project_onto_line_with_cancel(frame, CancellationToken::empty())
    }

    /// 可取消的正交投影。错误或取消均清理本次暂存并且没有部分结果。
    pub fn project_onto_line_with_cancel(
        &self, frame: LineProjectionFrame<'_>, cancel: CancellationToken<'_>,
    ) -> Result<LineProjection> {
        self.project_onto_line_with_cost(frame, cancel).map(|(value, _)| value)
    }

    /// 同时返回本次完整调用的实际受控峰值和冻结费用。
    pub fn project_onto_line_with_cost(
        &self, frame: LineProjectionFrame<'_>, cancel: CancellationToken<'_>,
    ) -> Result<(LineProjection, LineProjectionCost)> {
        project_published_wire(&self.0, frame, cancel, sdk_control())
    }
}

impl crate::OrdinaryIntersection {
    /// @brief 将普通交的面积、接触曲段与孤立点投到同一有理直线，再合并所有闭区间。
    /// @post 无法归并入正长区间的点会单列。结果自持，空输入保留参数帧。
    /// @complexity M 为面积外部邻边、曲段与点的总项数，O(M log(M+1)) 次比较，另计位长。
    /// @thread_safety 只读借用当前持有者，暂存独占，失败不交付部分结果。
    pub fn project_onto_line(&self, frame: LineProjectionFrame<'_>) -> Result<LineProjection> {
        self.project_onto_line_with_cancel(frame, CancellationToken::empty())
    }

    /// 可取消的整份普通交投影。
    pub fn project_onto_line_with_cancel(
        &self, frame: LineProjectionFrame<'_>, cancel: CancellationToken<'_>,
    ) -> Result<LineProjection> {
        self.project_onto_line_with_cost(frame, cancel).map(|(value, _)| value)
    }

    /// 同时给出受控峰值与冻结费用。边数只计实际参与的面积邻边与接触曲段。
    pub fn project_onto_line_with_cost(
        &self, frame: LineProjectionFrame<'_>, cancel: CancellationToken<'_>,
    ) -> Result<(LineProjection, LineProjectionCost)> {
        cosmos_region_boundary_checker::project_ordinary_parts(
            &self.area().0, self.contact_curves(), self.isolated_points(), frame, cancel, sdk_control(),
        )
    }
}

impl crate::WireIntersection {
    /// @brief 将线线或线面普通交按全部闭边与独立点一起投影到给定有理直线。
    /// @post 得到自持的精确闭区间，未覆盖单点单列。失败无部分结果。
    /// @complexity M 条边和点合计需 O(M log(M+1)) 次比较，另计幅值工作。
    pub fn project_onto_line(&self, frame: LineProjectionFrame<'_>) -> Result<LineProjection> {
        self.project_onto_line_with_cancel(frame, CancellationToken::empty())
    }

    /// 只读借用本次普通交和参数帧，可取消。
    pub fn project_onto_line_with_cancel(
        &self, frame: LineProjectionFrame<'_>, cancel: CancellationToken<'_>,
    ) -> Result<LineProjection> {
        self.project_onto_line_with_cost(frame, cancel).map(|(value, _)| value)
    }

    /// 同时给出受控成本。参与边数仅统计共同支撑中的实际闭边。
    pub fn project_onto_line_with_cost(
        &self, frame: LineProjectionFrame<'_>, cancel: CancellationToken<'_>,
    ) -> Result<(LineProjection, LineProjectionCost)> {
        cosmos_region_boundary_checker::project_wire_parts(
            &self.curves().0, self.isolated_points(), frame, cancel, sdk_control(),
        )
    }
}

fn sdk_control() -> u64 {
    size_of::<(
        [usize; 6], [LineProjectionFrame<'_>; 3], [CancellationToken<'_>; 3],
        [Result<(LineProjection, LineProjectionCost)>; 3],
    )>() as u64
}
