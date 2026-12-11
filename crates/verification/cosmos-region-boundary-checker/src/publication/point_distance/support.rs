use super::super::line_projection::scalar::Value;
use cosmos_intersection::ArcDirection;

/// 每条原闭边的有限极值证据。圆心查询使整个闭弧常值。
pub(super) enum Support<'a> {
    Point([Value<'a>; 2]),
    Arc { endpoints: [[Value<'a>; 2]; 2], direction: ArcDirection },
}
