//! 恢复原始图元。点和直段对保留定宽独立判定，含圆组合沿实际角域核对最小距离。

use crate::error::{observe_at, rejected, require};
use crate::round_segment_clearance::{self as straight, RoundSegmentClearanceKind};
use crate::segment_profile::{
    CircleTraversal, ClearanceSupport, RoundClearanceTarget, RoundSupport, RoutePiece, route::RoundScratch,
};
use core::cmp::Ordering::{self, Equal, Greater, Less};
use cosmos_foundation::{CancellationToken, ErrorStage, Result};
use cosmos_intersection::ArcDirection;
use cosmos_pointset_checker::{Point, RawPoint32};
use cosmos_region_boundary::round_segment_clearance::{RoundSegment, compare_round_segment_clearance};
use cosmos_support_checker::DirectedFragment::{Arc, Segment};

/// @brief 以原始编号读取两个正直径支撑，判断实际材料净距与整纳米下限的关系。
/// @pre 原始支撑都已校验。传入的下限至多 30 亿纳米，在声明的物理范围内保留完整次序。
/// @post 不按盒重叠推断命中，不合并左右角色。取消和核对失败不交付次序。
/// @complexity 每对固定次代数比较。圆图与距离暂存由同一调用独占，顺序复用。
pub(super) fn compare(
    [a, b]: [RoundSupport; 2], threshold: u32, work: &mut RoundScratch<'_, '_>, cancel: CancellationToken<'_>,
) -> Result<Ordering> {
    observe_at(cancel, ErrorStage::CandidateValidation)?;
    require(a.diameter_nm != 0 && b.diameter_nm != 0)?;
    let left = piece(a.support)?;
    if let RoutePiece::Line(first) = left {
        if let RoutePiece::Line(second) = piece(b.support)? {
            let pair = [
                RoundSegment { center: first, diameter_nm: a.diameter_nm },
                RoundSegment { center: second, diameter_nm: b.diameter_nm },
            ];
            let value = compare_round_segment_clearance(first, a.diameter_nm, second, b.diameter_nm, threshold)
                .ok_or_else(rejected)?;
            // 此处两侧都非空，独立差集检查的 None 只能表示严格大于。
            let expected = match straight::relation(pair, threshold) {
                Some(RoundSegmentClearanceKind::Equal) => Equal,
                Some(RoundSegmentClearanceKind::Less) => Less,
                None => Greater,
            };
            require(value == expected)?;
            return Ok(value);
        }
    }
    work.compare(left, a.diameter_nm, RoundClearanceTarget {
        support: b.support, diameter_nm: b.diameter_nm, threshold_nm: u64::from(threshold),
    })
}

pub(super) fn piece(target: ClearanceSupport) -> Result<RoutePiece> {
    let point = |[x, y]: [i32; 2]| Point::try_from_i32(RawPoint32::new(x, y));
    Ok(match target {
        ClearanceSupport::Point(p) => RoutePiece::Line([p; 2]),
        ClearanceSupport::Fragment(Segment { start, end }) => RoutePiece::Line([point(start)?, point(end)?]),
        ClearanceSupport::Fragment(f @ Arc { .. }) => RoutePiece::Arc(f),
        // 整周覆盖全部点。固定起点和方向不改变材料的最小净距。
        ClearanceSupport::Circle { center, through } => RoutePiece::Circle(CircleTraversal {
            center, start: through, direction: ArcDirection::Counterclockwise,
        }),
    })
}
