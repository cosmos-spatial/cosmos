use cosmos_foundation::{CancellationState, Result};
use cosmos_pointset_checker::{PointBatch, PointSetAdmission};

use crate::{PointSet, RawPoint32, RawPoint64, construct};

/// 在固定 P0 坐标系构造自持 PointSet。坐标单位为纳米，每轴允许 ±1 m（含端点）。
/// 同步只读借用原始批次，去重前最多 10,000,000 条。成功结果按 x 再按 y 排序。
/// n 为输入数，时间 O(n log(n+1) + n)，按受控工作集和完整阶段上界预留。
pub fn create_point_set_i32(points: &[RawPoint32]) -> Result<PointSet> {
    create(PointBatch::I32(points), None)
}

/// 与 32 位默认入口相同，持有同一取消状态至返回。调用方可并发请求取消。
pub fn create_point_set_i32_with_cancellation(
    points: &[RawPoint32],
    state: &CancellationState,
) -> Result<PointSet> {
    create(PointBatch::I32(points), Some(state))
}

/// 以 i64 原样验证坐标，验证成功后才收窄。其余集合合同与 32 位入口相同。
pub fn create_point_set_i64(points: &[RawPoint64]) -> Result<PointSet> {
    create(PointBatch::I64(points), None)
}

/// 与 64 位默认入口相同，持有同一取消状态至返回。调用方可并发请求取消。
pub fn create_point_set_i64_with_cancellation(
    points: &[RawPoint64],
    state: &CancellationState,
) -> Result<PointSet> {
    create(PointBatch::I64(points), Some(state))
}

fn create(source: PointBatch<'_>, cancellation: Option<&CancellationState>) -> Result<PointSet> {
    create_point_set_with_outer_control(source, cancellation, 0)
}

/// 计入仍活上层存储的受检构造。继续由同一批次的 Checker 签发点集。
pub fn create_point_set_with_outer_control(
    source: PointBatch<'_>,
    cancellation: Option<&CancellationState>,
    outer: u64,
) -> Result<PointSet> {
    let admission = PointSetAdmission::admit_with_outer_control(source, cancellation, outer)?;
    construct::construct(&admission)
        .and_then(|checked| checked.publish())
        .map_err(|error| admission.fail(error))
}
