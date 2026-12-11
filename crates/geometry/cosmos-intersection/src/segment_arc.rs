//! 合法端点建立后，以精确闭区间筛选已有载体候选。
use crate::{
    CandidatePoints, RationalCircleInput, RationalLineInput, SegmentArcCapacity, SegmentArcInput,
    endpoint_check,
    fragment_interval::{ArcInterval, LineInterval, filter},
    line_circle_candidates,
};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};

/// 求闭线段与指定方向单次非整圆闭弧的全部零、一或两个不同精确交点。
/// 输入同单位/坐标系/平面方向；先取消、检查载体/H/E/完整初始化缓冲，随后核四点
/// 共享二次域、分别关联载体及两对端点不同，负判别式路径也不跳过资格。
/// 缓冲依 segment_arc_capacity 预备，独占且与活输入分离；无理端点无需量化。
/// 非法前件/短缓冲为 InternalInvariantViolation；算术、容量和取消错误原传，Err 无部分点。
/// 成功只借独立输出，输入/工作区/容量可立即结束；端点包含，相切只保留一次，
/// CW 通过交换逆时针区间起止判定；支持长弧、半圆和跨右极值切口，无几何排序保证。
/// 固定次精确有理运算/比较，L=max(E,58H+36)，保守 O(L³) 时间/O(L) 工作和输出。
/// 无分配、unsafe、近似、折线化或隐式并行；同一区一次仅供一个调用独占。
pub fn segment_arc_intersections<'o>(
    input: SegmentArcInput<'_, '_, '_>,
    workspace: &mut [u32],
    output: &'o mut [u32],
    capacity: &SegmentArcCapacity,
    cancel: CancellationToken<'_>,
) -> Result<CandidatePoints<'o>> {
    observe(cancel)?;
    preflight(&input, workspace, output, capacity)?;
    let line = RationalLineInput {
        a: input.carriers.a,
        b: input.carriers.b,
        c: input.carriers.c,
    };
    let circle = RationalCircleInput {
        h: input.carriers.h,
        k: input.carriers.k,
        radius_squared: input.carriers.radius_squared,
    };
    for point in [input.segment_start, input.segment_end] {
        endpoint_check::check_line(point, &line, workspace, &capacity.comparison, cancel)?;
    }
    for point in [input.arc_start, input.arc_end] {
        endpoint_check::check_circle(point, &circle, workspace, &capacity.comparison, cancel)?;
    }
    let segment = LineInterval::new(
        [input.segment_start, input.segment_end],
        workspace,
        &capacity.comparison,
        cancel,
    )?;
    let arc = ArcInterval::new(
        [input.arc_start, input.arc_end],
        circle,
        input.direction,
        workspace,
        &capacity.comparison,
        cancel,
    )?;
    let candidates =
        line_circle_candidates(input.carriers, workspace, output, &capacity.carrier, cancel)?;
    let result = filter(
        candidates,
        workspace,
        &capacity.comparison,
        cancel,
        |point, scratch| {
            Ok(
                segment.contains(point, scratch, &capacity.comparison, cancel)?
                    && arc.contains(point, scratch, &capacity.comparison, cancel)?,
            )
        },
    )?;
    observe(cancel)?;
    Ok(result)
}

fn preflight(
    input: &SegmentArcInput<'_, '_, '_>,
    workspace: &[u32],
    output: &[u32],
    capacity: &SegmentArcCapacity,
) -> Result<()> {
    if workspace.len() < capacity.workspace_layout().capacity()
        || output.len() < capacity.output_layout().capacity()
    {
        return Err(invalid());
    }
    crate::line_circle::preflight(&input.carriers, workspace, output, &capacity.carrier)?;
    crate::overlap_preflight::check_endpoint_bits(
        [
            input.segment_start,
            input.segment_end,
            input.arc_start,
            input.arc_end,
        ],
        capacity.endpoint_max_bits(),
    )
}
fn observe(cancel: CancellationToken<'_>) -> Result<()> {
    if cancel.is_cancelled() {
        Err(Error::new(ErrorCode::Cancelled))
    } else {
        Ok(())
    }
}
fn invalid() -> Error {
    Error::new(ErrorCode::InternalInvariantViolation)
}
