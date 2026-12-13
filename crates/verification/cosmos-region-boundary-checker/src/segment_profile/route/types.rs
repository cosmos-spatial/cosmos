use crate::arc_profile::ArcClearanceParameter;
use crate::segment_profile::ClearanceParameter;
use cosmos_pointset_checker::Point;
use cosmos_region_boundary::arc_profile::CircleTraversal;
use cosmos_support_checker::DirectedFragment;

/// 原输入中的一次经过。即使两片完全重合，原序号仍各自保留。
#[derive(Clone, Copy)]
pub enum RoutePiece {
    /// 有向直段，允许两端同位的停驻。
    Line([Point; 2]),
    /// 起终点不同的有向圆弧，不接受直段变体。
    Arc(DirectedFragment),
    /// 经过指定出发点的一整周。
    Circle(CircleTraversal),
}

/// 仅由输入声明确定路径两端是否属于同一次经过。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RouteDomain {
    /// 独立起讫，包括回到出发点的行程。
    Travel,
    /// 闭合的周期参数域。第一片起点与最后一片终点是同一时刻。
    Loop,
}

/// 原片的精确局部参数。圆弧图号和半角正切均相对当前片解释。
#[derive(Clone, Copy, Debug)]
pub enum RouteParameter {
    Line(ClearanceParameter),
    Circular(ArcClearanceParameter),
}
