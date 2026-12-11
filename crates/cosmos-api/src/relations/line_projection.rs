use crate::{CancellationToken, Region, Result, WireSet};
use cosmos_region_boundary_checker::{project_published_region, project_published_wire};
use core::mem::size_of;

pub use cosmos_intersection::RationalInputLimbs as ProjectionRational;
pub use cosmos_region_boundary_checker::{
    LineProjectionCost, LineProjectionFrame, LineProjectionFrameView, ProjectedInterval,
    PublishedLineProjection as LineProjection,
};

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

fn sdk_control() -> u64 {
    size_of::<(
        [usize; 6], [LineProjectionFrame<'_>; 3], [CancellationToken<'_>; 3],
        [Result<(LineProjection, LineProjectionCost)>; 3],
    )>() as u64
}
