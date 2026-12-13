use super::types::{RouteDomain, RouteParameter, RoutePiece};
use crate::segment_profile::{ClearanceMapCost, ClearanceObstacle};
use core::cmp::Ordering;
use cosmos_memory::SharedBuffer;

/// 原路径切片中的零基序号及对应的局部位置。脱离路径后只保留数值。
#[derive(Clone, Copy, Debug)]
pub struct RoutePosition {
    pub piece: u32,
    pub parameter: RouteParameter,
}

/// 一个经过类上的比较及其右侧开区间。到达片与出发片可有不同的参数类型。
#[derive(Clone, Copy, Debug)]
pub struct RouteKnot {
    pub(super) position: RoutePosition,
    pub(super) incoming: Option<RoutePosition>,
    pub(super) at: Ordering,
    pub(super) after: Option<Ordering>,
}

impl RouteKnot {
    /// 在接头处取出发片零参数，独立终点保留末片真实尾参数。
    pub fn position(self) -> RoutePosition { self.position }
    /// 仅接头有第二份来源。单片闭环的两个位置属于同一原片。
    pub fn incoming(self) -> Option<RoutePosition> { self.incoming }
    pub fn at(self) -> Ordering { self.at }
    /// 周期域最后一个开区间回到首行，只有独立行程的终点返回 None。
    pub fn after(self) -> Option<Ordering> { self.after }
}

/// 沿原路径的有序三态分段。单目标按值保存，多目标借用整批闭支撑。
pub struct RouteClearanceProfile<'a, T = ClearanceObstacle> {
    pub(super) pieces: &'a [RoutePiece],
    pub(super) domain: RouteDomain,
    pub(super) source: T,
    pub(super) borrowed_target_bytes: usize,
    pub(super) len: usize,
    pub(super) words: SharedBuffer<u64>,
    pub(super) cost: ClearanceMapCost,
}

/// 非空目标组的最小净距裕量相对于零的比较。原片及原目标均由结果借用。
pub type RouteMarginProfile<'a> = RouteClearanceProfile<'a, &'a [ClearanceObstacle]>;

impl RouteClearanceProfile<'_> {
    pub fn obstacle(&self) -> ClearanceObstacle { self.source }
}

impl<'a> RouteMarginProfile<'a> {
    pub fn targets(&self) -> &'a [ClearanceObstacle] { self.source }
}

impl<'a, T> RouteClearanceProfile<'a, T> {
    pub fn pieces(&self) -> &'a [RoutePiece] { self.pieces }
    pub fn domain(&self) -> RouteDomain { self.domain }
    pub fn len(&self) -> usize { self.len }
    pub fn is_empty(&self) -> bool { self.len == 0 }
    pub fn cost(&self) -> ClearanceMapCost { self.cost }

    /// O(1) 读取，越界返回 None，不申请存储。
    pub fn get(&self, index: usize) -> Option<RouteKnot> {
        super::codec::read(self.pieces, self.words.as_slice(), index)
    }

    pub fn iter(&self) -> impl ExactSizeIterator<Item = RouteKnot> + '_ {
        (0..self.len).map(|i| self.get(i).expect("冻结切点已逐行核验"))
    }
}
