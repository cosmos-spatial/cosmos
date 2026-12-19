//! 只读比较普通或代数投影的单个最小宽度。外层已扣除原投影，取消状态在此换手。
use super::{with_control,with_state_covered};
use crate::{
    AlgebraicProjection, CancellationToken, LineProjection, LineProjectionCost,
    ProjectionMinimum, ProjectionWidthKind, Result,
};
use core::mem::size_of;
use cosmos_region_boundary_checker::algebraic_projection_ops as ops;

type Answer = Option<ProjectionMinimum>;
const CONTROL: usize = size_of::<(
    [&AlgebraicProjection;4], [&LineProjection;4], [ProjectionWidthKind;6], [u64;6],
    [CancellationToken<'_>;6], [Result<Answer>;5], [Result<(Answer,LineProjectionCost)>;4],
)>();

/// 普通投影的端点按行借读。调用结束后不保留任何原记录。
pub fn ordinary(
    image: &LineProjection, kind: ProjectionWidthKind, limit: u64, outer: u64, cancel: CancellationToken<'_>,
) -> Result<Answer> {
    let fixed = with_control(with_state_covered(outer,cancel)?,CONTROL)?;
    ops::ordinary_minimum_width(image,kind,limit,cancel,fixed).map(|v|v.0)
}

/// 代数投影与实际截面保留高次端点。失败时不返回未经检查的下标。
pub fn algebraic(
    image: &AlgebraicProjection, kind: ProjectionWidthKind, limit: u64, outer: u64, cancel: CancellationToken<'_>,
) -> Result<Answer> {
    let fixed = with_control(with_state_covered(outer,cancel)?,CONTROL)?;
    ops::algebraic_minimum_width(image,kind,limit,cancel,fixed).map(|v|v.0)
}

#[cfg(test)]
#[test]
fn minimum_width_transfers_the_cancel_state_and_the_exact_owner_once() {
    use crate::{CancellationState,ErrorCode,LineProjectionFrame,Region};
    let state = CancellationState::new();
    let token = state.token();
    let kind = ProjectionWidthKind::Occupied;
    let region = Region::rectangle([-2,0],[3,2]).unwrap();
    let line = region.project_onto_line(LineProjectionFrame::from_integers([0,0],[3,4])).unwrap();
    let exact = line.to_algebraic().unwrap();
    let check = |peak:u64,run:&dyn Fn(u64) -> Result<Answer>| {
        let outer = 16*1024*1024*1024u64 - peak - CONTROL as u64 + token.borrowed_state_bytes() as u64;
        assert_eq!(run(outer).unwrap().unwrap().tie_count,1);
        assert_eq!(run(outer+1).unwrap_err().code,ErrorCode::BudgetExceeded);
    };
    let (_,cost) = line.compare_minimum_width_nm_with_cost(kind,4,token).unwrap();
    check(cost.peak_controlled_bytes,&|n| ordinary(&line,kind,4,n,token));
    let (_,cost) = exact.compare_minimum_width_nm_with_cost(kind,4,token).unwrap();
    check(cost.peak_controlled_bytes,&|n| algebraic(&exact,kind,4,n,token));
}
