//! 多片段路径上的定位结果与周期可行分量。

use super::{RouteClearanceProfile, RouteKnot, RoutePosition};
use crate::segment_profile::{ClearanceCondition, ClearanceObstacle, ClearancePoint};
use core::cmp::Ordering;
use cosmos_memory::SharedBuffer;

/// 一次原片查询。保留来参及其表达式，组号相对借用的原图解释。
#[derive(Clone, Copy)]
pub struct RouteLocation<'m, T = ClearanceObstacle> {
    pub(super) profile: &'m RouteClearanceProfile<'m, T>,
    pub(super) position: RoutePosition,
    pub(super) point: ClearancePoint,
    pub(super) group: usize,
    pub(super) event: bool,
    pub(super) relation: Ordering,
}

impl<T> RouteLocation<'_, T> {
    pub fn position(self) -> RoutePosition { self.position }
    pub fn point(self) -> ClearancePoint { self.point }
    pub fn relation(self) -> Ordering { self.relation }
    pub fn is_event(self) -> bool { self.event }
    /// 命中切点取其编号，落在开区间取左组编号。闭环末片尾端属于第 0 组。
    pub fn group_index(self) -> usize { self.group }
    /// 查询所在组。开区间返回其出发切点，查询本身的坐标由 position 给出。
    pub fn knot(self) -> RouteKnot { self.profile.get(self.group).expect("定位组已核验") }
}

/// 在原参数域上取极大连通分量。边界保留接头的两份身份。
#[derive(Clone, Copy, Debug)]
pub struct RouteInterval {
    pub(super) start: RouteKnot,
    pub(super) end: RouteKnot,
    pub(super) includes_start: bool,
    pub(super) includes_end: bool,
    pub(super) wraps: bool,
    pub(super) full: bool,
}

impl RouteInterval {
    pub fn start(self) -> RouteKnot { self.start }
    pub fn end(self) -> RouteKnot { self.end }
    pub fn includes_start(self) -> bool { self.includes_start }
    pub fn includes_end(self) -> bool { self.includes_end }
    /// 分量含闭环回到起点的最后一个开区间。即使不含起点也可为真。
    pub fn wraps(self) -> bool { self.wraps }
    /// 仅周期域全体可行时为真，此时两端都指向首组并闭合。
    pub fn is_full_loop(self) -> bool { self.full }
}

/// 同一已验关系的全部可行经过，借用已核验原图。原图接缝上的合并只影响读取。
pub struct RouteFeasible<'m, T = ClearanceObstacle, C = ClearanceCondition> {
    pub(super) profile: &'m RouteClearanceProfile<'m, T>,
    pub(super) condition: C,
    pub(super) borrowed_rule_bytes: usize,
    pub(super) runs: SharedBuffer<u64>,
}

impl<'m> RouteLocation<'m, &'m [ClearanceObstacle]> {
    /// 当前原图按原号借用的完整目标组。
    pub fn targets(self) -> &'m [ClearanceObstacle] { self.profile.targets() }

    /// 继续借用原图与两份输入，仅计本次传入的取消状态。
    pub(in crate::segment_profile) fn borrowed(
        self, cancel: cosmos_foundation::CancellationToken<'_>,
    ) -> cosmos_foundation::Result<u64> {
        super::query::borrowed(self.profile, cancel)
    }
}
