//! 由已核验的真段恢复原片位置。开界是极限位置，不能因此认作可选时刻。

use super::{RouteClearanceProfile, RouteDomain, RouteFeasible, RoutePiece, RoutePosition, RouteVisit, visit};
use crate::error::{rejected, require};
use crate::segment_profile::{ClearanceFeet, ClearanceObstacle};
use cosmos_foundation::Result;
use cosmos_memory::SharedBuffer;
use cosmos_pointset_checker::Point;
use cosmos_support_checker::DirectedFragment;

/// 可行域中达到距离下确界的一个极大连通分量。两端同位也可能是整环或缺一点的环。
#[derive(Clone, Copy)]
pub struct RouteOptimalInterval {
    start: RouteVisit,
    end: RouteVisit,
    includes_start: bool,
    includes_end: bool,
    wraps: bool,
    full: bool,
    singleton: bool,
}

impl RouteOptimalInterval {
    pub fn start(self) -> RouteVisit { self.start }
    pub fn end(self) -> RouteVisit { self.end }
    pub fn includes_start(self) -> bool { self.includes_start }
    pub fn includes_end(self) -> bool { self.includes_end }
    pub fn wraps(self) -> bool { self.wraps }
    pub fn is_full_loop(self) -> bool { self.full }
    pub fn is_singleton(self) -> bool { self.singleton }
}

/// 非空可行域上的下确界和所有实际达值时刻。借用原可行集，见证可以在开界上。
pub struct RouteFeasibleNearest<'a, T = ClearanceObstacle, C = crate::segment_profile::ClearanceCondition> {
    pub(super) set: &'a RouteFeasible<'a, T, C>,
    pub(super) reference: Point,
    pub(super) witness: RouteVisit,
    pub(super) included: bool,
    pub(super) runs: SharedBuffer<u64>,
}

impl<T, C> RouteFeasibleNearest<'_, T, C> {
    pub fn reference(&self) -> Point { self.reference }
    pub fn infimum_visit(&self) -> RouteVisit { self.witness }
    pub fn infimum_pair(&self) -> ClearanceFeet { self.witness.feet() }
    /// 只判断见证的特定时刻是否可取。常值开段可达时，所用的开界仍可能被排除。
    pub fn pair_attained(&self) -> bool { self.included }
    pub fn attained(&self) -> bool { !self.is_empty() }
    pub fn is_empty(&self) -> bool { self.runs.is_empty() }
    pub fn len(&self) -> usize { self.view().len() }

    /// O(1) 读取。跨缝合并项排第一，超出分量数返回 None。
    pub fn get(&self, index: usize) -> Option<RouteOptimalInterval> {
        if index >= self.len() { return None; }
        Some(self.view().interval(index).expect("最优分量边界已核验"))
    }

    pub fn iter(&self) -> impl ExactSizeIterator<Item = RouteOptimalInterval> + '_ {
        (0..self.len()).map(|i| self.get(i).expect("最优分量已核验"))
    }

    fn view(&self) -> View<'_, T> {
        View { profile: self.set.profile, reference: self.reference, words: self.runs.as_slice() }
    }
}

pub(super) struct View<'a, T> {
    pub profile: &'a RouteClearanceProfile<'a, T>,
    pub reference: Point,
    pub words: &'a [u64],
}

pub(super) fn constant(piece: RoutePiece, q: Point) -> bool {
    match piece {
        RoutePiece::Line([a, b]) => a == b,
        RoutePiece::Circle(c) => c.center == q,
        RoutePiece::Arc(DirectedFragment::Arc { center, .. }) => center == [q.x(), q.y()],
        RoutePiece::Arc(_) => false,
    }
}

impl<T> View<'_, T> {
    fn joins(&self) -> bool {
        self.profile.domain == RouteDomain::Loop && self.words.first() == Some(&0)
            && self.words.last().is_some_and(|&b| b % 2 == 1 && b / 2 + 1 == self.profile.len() as u64)
    }

    pub fn len(&self) -> usize {
        self.words.len() / 2 - usize::from(self.words.len() >= 4 && self.joins())
    }

    /// 偶号是切点。只有已核验且严格落在开区间内的投影或径向点才直接按奇号恢复。
    pub fn visit(&self, id: usize) -> Result<RouteVisit> {
        let k = self.profile.get(id / 2).ok_or_else(rejected)?;
        let pos = k.position();
        let piece = *self.profile.pieces.get(pos.piece as usize).ok_or_else(rejected)?;
        let (position, incoming) = if id % 2 == 0 {
            (pos, k.incoming())
        } else {
            let parameter = visit::stationary(piece, self.reference)?.ok_or_else(rejected)?;
            (RoutePosition { piece: pos.piece, parameter }, None)
        };
        let point = visit::point(piece, position.parameter)?;
        Ok(RouteVisit { position, incoming, feet: ClearanceFeet::fixed_point(point, self.reference) })
    }

    /// 奇号边界或为整段等距的开界，或为严格内点。后者不可能和两侧切点一起获胜。
    pub fn interval(&self, index: usize) -> Result<RouteOptimalInterval> {
        require(index < self.len())?;
        let joined = index == 0 && self.joins();
        let full = joined && self.words.len() == 2;
        let first = if joined && !full { self.words.len() - 2 } else { index * 2 };
        let a = usize::try_from(self.words[first]).map_err(|_| rejected())?;
        let b = usize::try_from(self.words[index * 2 + 1]).map_err(|_| rejected())?;
        if a == b && a % 2 == 1 && !joined {
            let pos = self.profile.get(a / 2).ok_or_else(rejected)?.position();
            if !constant(self.profile.pieces[pos.piece as usize], self.reference) {
                let p = self.visit(a)?;
                return Ok(RouteOptimalInterval {
                    start: p, end: p, includes_start: true, includes_end: true,
                    wraps: false, full: false, singleton: true,
                });
            }
        }
        let end = b.div_ceil(2);
        let last = end == self.profile.len();
        let start = self.visit(a - a % 2)?;
        let end = self.visit(if last { 0 } else { end * 2 })?;
        Ok(RouteOptimalInterval {
            start, end, includes_start: a % 2 == 0, includes_end: full || b % 2 == 0,
            wraps: joined || last, full, singleton: !joined && a == b && a % 2 == 0,
        })
    }
}
