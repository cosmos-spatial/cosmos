//! 原路径到给定点的全部最近经过。结果不把局部足点编号当作全局经过编号。

use super::{RouteDomain, RoutePiece, RoutePosition};
use crate::segment_profile::{ClearanceFeet, ClearancePoint};
use cosmos_memory::SharedBuffer;
use cosmos_pointset_checker::Point;

/// 一个最近经过，接头有到达和出发两种原片身份。可按值保存。
#[derive(Clone, Copy)]
pub struct RouteVisit {
    pub(super) position: RoutePosition,
    pub(super) incoming: Option<RoutePosition>,
    pub(super) feet: ClearanceFeet,
}

impl RouteVisit {
    pub fn position(self) -> RoutePosition { self.position }
    pub fn incoming(self) -> Option<RoutePosition> { self.incoming }
    pub fn point(self) -> ClearancePoint { self.feet.source() }
    /// 最近经过到参考点的点对。用 compare_distance_nm 比较真实最小距离和整纳米阈值。
    pub fn feet(self) -> ClearanceFeet { self.feet }
}

/// 原路径上的极大闭分量。单点的两端为同一经过，整环单独标明。
#[derive(Clone, Copy)]
pub struct RouteNearestInterval {
    pub(super) start: RouteVisit,
    pub(super) end: RouteVisit,
    pub(super) wraps: bool,
    pub(super) full: bool,
    pub(super) singleton: bool,
}

impl RouteNearestInterval {
    pub fn start(self) -> RouteVisit { self.start }
    pub fn end(self) -> RouteVisit { self.end }
    pub fn wraps(self) -> bool { self.wraps }
    pub fn is_full_loop(self) -> bool { self.full }
    pub fn is_singleton(self) -> bool { self.singleton }
}

/// 对一个整纳米参考点的全部最近时刻。借用已验证的连续原片序列。
pub struct RouteNearest<'a> {
    pub(super) pieces: &'a [RoutePiece],
    pub(super) domain: RouteDomain,
    pub(super) reference: Point,
    pub(super) runs: SharedBuffer<u64>,
}

impl<'a> RouteNearest<'a> {
    pub fn pieces(&self) -> &'a [RoutePiece] { self.pieces }
    pub fn domain(&self) -> RouteDomain { self.domain }
    pub fn reference(&self) -> Point { self.reference }
}
