//! 规范 01 §4.25 已检原片上的严格内点与有限禁点避让。

mod capacity;
mod projection;
mod recovery;

pub use capacity::{InteriorPointCapacity, interior_point_capacity};

use cosmos_foundation::{CancellationToken, Result};
use cosmos_numeric::{IntegerSign, QuadraticWorkspace, quadratic_comparison_capacity};

use crate::{
    ExactCoordinate, ExactPoint, FragmentPointLocation, PointInput, PrimitiveFragment, QualifiedFragment,
    fragment_interval::view, overlap_preflight::{bits, invalid, observe}, storage::slots,
};

use capacity::overflow;

/// 在已检非零原片上构造精确严格内点，避开给定列表的全部点。
/// 输入使用同一坐标系和单位。允许禁点重复或不在原片上；所有点须共享各自二次域。
/// 垂直线使用 y，其他线段使用 x；弧采用原遍历首个 x 单调片并保持原圆解析语义。
/// 先取消并预检完整初始化输出、暂存和原片位许可。禁点域不合法返回 `ContractMismatch`。
/// 原片及禁点的合法分量超出许可、幅值区或精度不足时返回 `RepresentationCapacityExceeded`。
/// 底层数值和取消错误原传。失败不交点，暂存或输出可有部分写入。
/// 成功点只借输出。O(m L³ + L³ log(L+1)) 时间、O(L) 暂存位，m 为禁点数，
/// L 为输入分量许可。无分配，无共享状态，禁点投影线性扫描且不建立第二份列表。
pub fn strict_fragment_interior_point<'o>(
    fragment: QualifiedFragment<'_, '_, '_>, forbidden: &[PointInput<'_, '_, '_>],
    output: &'o mut [u32], workspace: &mut [u32], capacity: &InteriorPointCapacity,
    cancel: CancellationToken<'_>,
) -> Result<ExactPoint<'o>> {
    observe(cancel)?;
    if output.len() < capacity.output_layout().capacity() || workspace.len() < capacity.workspace_layout().capacity() {
        return Err(overflow());
    }
    capacity.check_fragment(fragment)?;
    let (extreme, workspace) = workspace.split_at_mut(capacity.extreme_words * 8);
    let [xc, _, yc, yb] = slots(output, capacity.output_words);
    let point = match fragment.fragment() {
        PrimitiveFragment::Segment { line, endpoints: [a, b] } => {
            let use_x = !matches!(line.b.numerator().sign(), IntegerSign::Zero);
            let (bounds, input, dependent, coefficient, divisor) = if use_x {
                ([a.x, b.x], xc, yc, line.a, line.b)
            } else {
                ([a.y, b.y], yc, xc, line.b, line.a)
            };
            let independent = projection::separate(bounds, use_x, forbidden, input, workspace, capacity, cancel)?;
            let work = QuadraticWorkspace::from_buffer(workspace, &capacity.recovery)?;
            let dependent = recovery::line(&independent, coefficient, divisor, line, dependent, work, cancel)?;
            let independent = ExactCoordinate { center: independent, radical: None };
            if use_x { ExactPoint { x: independent, y: dependent } } else { ExactPoint { x: dependent, y: independent } }
        }
        PrimitiveFragment::Arc { circle, endpoints, direction } => {
            let (x, positive) = projection::arc(endpoints, circle, direction, forbidden, xc, extreme, workspace, capacity, cancel)?;
            let work = QuadraticWorkspace::from_buffer(workspace, &capacity.recovery)?;
            let y = recovery::arc(&x, circle, positive, yc, yb, work, cancel)?;
            ExactPoint { x: ExactCoordinate { center: x, radical: None }, y }
        }
    };
    let l = [&point.x, &point.y].into_iter().fold(capacity.input_bits, |l, value| {
        let (center, branch) = value.components();
        l.max(bits(center)).max(branch.map_or(1, |(_, b)| bits(b)))
    });
    let compare = quadratic_comparison_capacity(l)?;
    let x = view(&point.x, workspace, &compare, cancel)?;
    let y = view(&point.y, workspace, &compare, cancel)?;
    let input = PointInput { x: &x, y: &y };
    if fragment.locate_point(input, workspace, &compare, cancel)? != FragmentPointLocation::Interior {
        return Err(invalid());
    }
    observe(cancel)?;
    Ok(point)
}
