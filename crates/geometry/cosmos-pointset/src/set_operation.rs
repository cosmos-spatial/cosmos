use core::cmp::Ordering::{Equal, Greater, Less};

use cosmos_foundation::{CancellationState, Result};
use cosmos_pointset_checker::{
    PointSetOperationAdmission,
    PointSetOperation::{self, Difference, Intersection, SymmetricDifference, Union},
};

use crate::{Point, PointSet, compare_xy, construct};

/// 求两份 P0 整纳米点集的并集。坐标逐轴精确比较，输出按带符号的
/// (x, y) 严格递增。空结果无动态存储。非空结果自持，可接续集合运算。
///
/// n、m 为输入点数，k 为结果点数。完整调用耗时 O(n+m)，辅助空间
/// O(1)，结果占 k 个坐标字及一个共享控制块。结果超过 10,000,000 点
/// 返回表示容量错误，资源不足和实际分配失败各自返回原错误。
pub fn unite_point_sets(left: &PointSet, right: &PointSet) -> Result<PointSet> {
    apply(left, right, Union, None)
}

/// 求两份 P0 整纳米点集的并集。与默认入口共享精度、资源和复杂度合同。
/// 调用方可并发请求取消，失败时归还本次全部暂存并保持两个输入。
pub fn unite_point_sets_with_cancellation(
    left: &PointSet,
    right: &PointSet,
    state: &CancellationState,
) -> Result<PointSet> {
    apply(left, right, Union, Some(state))
}

/// 求两份 P0 整纳米点集共同含有的点。精度、资源、顺序和复杂度同
/// [`unite_point_sets`]。任一操作数为空时结果为空。
pub fn intersect_point_sets(left: &PointSet, right: &PointSet) -> Result<PointSet> {
    apply(left, right, Intersection, None)
}

/// 求两份 P0 整纳米点集的交集，调用方可并发请求取消。
/// 精度、资源和复杂度同 [`intersect_point_sets`]。
pub fn intersect_point_sets_with_cancellation(
    left: &PointSet,
    right: &PointSet,
    state: &CancellationState,
) -> Result<PointSet> {
    apply(left, right, Intersection, Some(state))
}

/// 求属于左输入且不属于右输入的 P0 整纳米点。操作数次序参与语义。
/// 精度、资源、顺序和复杂度同 [`unite_point_sets`]。
pub fn difference_point_sets(left: &PointSet, right: &PointSet) -> Result<PointSet> {
    apply(left, right, Difference, None)
}

/// 求 P0 整纳米点集的有序差，调用方可并发请求取消。
/// 精度、资源和复杂度同 [`difference_point_sets`]。
pub fn difference_point_sets_with_cancellation(
    left: &PointSet,
    right: &PointSet,
    state: &CancellationState,
) -> Result<PointSet> {
    apply(left, right, Difference, Some(state))
}

/// 求恰好属于一份输入的 P0 整纳米点。精度、资源、顺序和复杂度同
/// [`unite_point_sets`]。两集合相同则结果为空。
pub fn symmetric_difference_point_sets(left: &PointSet, right: &PointSet) -> Result<PointSet> {
    apply(left, right, SymmetricDifference, None)
}

/// 求 P0 整纳米点集的对称差，调用方可并发请求取消。
/// 精度、资源和复杂度同 [`symmetric_difference_point_sets`]。
pub fn symmetric_difference_point_sets_with_cancellation(
    left: &PointSet,
    right: &PointSet,
    state: &CancellationState,
) -> Result<PointSet> {
    apply(left, right, SymmetricDifference, Some(state))
}

fn apply(
    left: &PointSet,
    right: &PointSet,
    operation: PointSetOperation,
    state: Option<&CancellationState>,
) -> Result<PointSet> {
    apply_point_set_operation_with_outer_control(left, right, operation, state, 0)
}

/// 计入仍活上层存储的同维布尔。候选与检查沿用现有准入结果。
pub fn apply_point_set_operation_with_outer_control(
    left: &PointSet,
    right: &PointSet,
    operation: PointSetOperation,
    state: Option<&CancellationState>,
    outer: u64,
) -> Result<PointSet> {
    let admission = PointSetOperationAdmission::admit_with_outer_control(left, right, operation, state, outer)?;
    build_and_publish(&admission).map_err(|error| admission.fail(error))
}

fn build_and_publish(admission: &PointSetOperationAdmission<'_>) -> Result<PointSet> {
    if admission.result_capacity_bound() == 0 {
        return admission.candidate(0)?.verify()?.publish();
    }
    let mut count = 0u64;
    visit(admission, |_| {
        // 每次输出至少消费一项。准入已核对两输入总数可表示。
        count += 1;
        Ok(())
    })?;
    let mut candidate = admission.candidate(count)?;
    if count != 0 {
        visit(admission, |point| candidate.append(point.x(), point.y()))?;
    }
    candidate.verify()?.publish()
}

/// 每一步从两个有符号坐标序列中消费当前最小点。
/// 相同点同时推进两侧，所以每个有效点只访问一次，且访问次序严格递增。
/// 计数和写出各耗时 O(n+m)，每 256 次推进以及段尾观察取消。
fn visit(
    admission: &PointSetOperationAdmission<'_>,
    mut accept: impl FnMut(Point) -> Result<()>,
) -> Result<()> {
    let [left, right] = admission.operands();
    let [left_only, both, right_only] = match admission.operation() {
        Union => [true, true, true],
        Intersection => [false, true, false],
        Difference => [true, false, false],
        SymmetricDifference => [true, false, true],
    };
    let cancel = admission.cancellation();
    construct::observe(cancel)?;
    let (mut a, mut b) = (0u64, 0u64);
    let mut x = next_point(left, &mut a)?;
    let mut y = next_point(right, &mut b)?;
    let mut position = 0usize;
    loop {
        if position % 256 == 0 {
            construct::observe(cancel)?;
        }
        let (point, keep) = match (x, y) {
            (Some(p), Some(q)) => match compare_xy(p, q) {
                Less => {
                    x = next_point(left, &mut a)?;
                    (p, left_only)
                }
                Equal => {
                    x = next_point(left, &mut a)?;
                    y = next_point(right, &mut b)?;
                    (p, both)
                }
                Greater => {
                    y = next_point(right, &mut b)?;
                    (q, right_only)
                }
            },
            (Some(p), None) => {
                x = next_point(left, &mut a)?;
                (p, left_only)
            }
            (None, Some(q)) => {
                y = next_point(right, &mut b)?;
                (q, right_only)
            }
            (None, None) => return construct::observe(cancel),
        };
        if keep {
            accept(point)?;
        }
        position += 1;
    }
}

fn next_point(points: &PointSet, position: &mut u64) -> Result<Option<Point>> {
    if *position == points.len() {
        return Ok(None);
    }
    let point = points.get(*position)?;
    *position += 1;
    Ok(Some(point))
}
