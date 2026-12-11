use crate::{CancellationToken, ContourRelationConclusion, ContourSelfRelationConclusion, DirectedContour, Result};
use cosmos_support_checker::{recognize_integer_cross_contour_relation, recognize_integer_self_relation};
use core::mem::size_of;

/// 查询各条原轮廓的自身穿越、接触或非零重叠。报告位置按实际提交的批次与片段顺序解释。
pub fn contour_self_relation(contours: &[DirectedContour<'_>]) -> Result<ContourSelfRelationConclusion> {
    contour_self_relation_with_cancel(contours, CancellationToken::empty())
}

/// 可取消的自身关系查询。无报告表示批中每条轮廓都无自身关系。
pub fn contour_self_relation_with_cancel(
    contours: &[DirectedContour<'_>], cancel: CancellationToken<'_>,
) -> Result<ContourSelfRelationConclusion> {
    let control = size_of::<([&[DirectedContour<'_>]; 2], [CancellationToken<'_>; 2], [Result<ContourSelfRelationConclusion>; 2], u64)>() as u64;
    recognize_integer_self_relation(contours, cancel, control)
}

/// 查询不同原轮廓之间的穿越、接触或非零重叠。报告含原始位置和实际经过。
pub fn cross_contour_relation(contours: &[DirectedContour<'_>]) -> Result<ContourRelationConclusion> {
    cross_contour_relation_with_cancel(contours, CancellationToken::empty())
}

/// 可取消的跨轮廓关系查询。无报告表示不同轮廓两两无共同几何。
pub fn cross_contour_relation_with_cancel(
    contours: &[DirectedContour<'_>], cancel: CancellationToken<'_>,
) -> Result<ContourRelationConclusion> {
    let control = size_of::<([&[DirectedContour<'_>]; 2], [CancellationToken<'_>; 2], [Result<ContourRelationConclusion>; 2], u64)>() as u64;
    recognize_integer_cross_contour_relation(contours, cancel, control)
}
