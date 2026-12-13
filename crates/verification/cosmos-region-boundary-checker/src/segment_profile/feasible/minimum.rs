//! 将距离下确界的几何见证和实际可行的时刻分开。只保存必要的参数或原域借用。

use super::{FeasibleInterval, circular_objective::Circular, domain::Domain};
use super::super::{ClearanceFeet, ClearanceParameter, ClearancePoint};
use super::super::map::Path;
use crate::arc_profile::ArcClearanceParameter as Time;
use crate::error::rejected;
use cosmos_foundation::Result;
use cosmos_pointset_checker::Point;
use cosmos_region_boundary::arc_profile::CircleTraversal;
use cosmos_support_checker::DirectedFragment;

/// 非空直段可行域到固定参考点的距离下确界及其全部最优参数。
/// 若最近的极限位置均被排除，仍有下确界，此时最优解集为空。
/// `infimum_pair()` 给出距离点对，`attained()` 判是否达到。用 `iter()` 读取最优分量，
/// 用 `locate(t)` 回查实际最优时刻在原图上的位置与目标状态。
pub type FeasibleNearest<'a> = PointMinimum<'a,[Point;2],2>;
/// 普通有向圆弧可行域内的全部最近时刻。
/// `iter()` 枚举最优分量，`locate(t)` 只命中实际达值时刻。`attained()` 判是否有解，
/// `pair_attained()` 单独判断 `infimum_pair()` 所用时刻是否可行，圆心常值时两者可能不同。
pub type ArcFeasibleNearest<'a> = PointMinimum<'a,DirectedFragment,3>;
/// 整圆一周可行域内的全部最近时刻。出发与返回各占一个位置。
/// `attained()` 判能否达到下确界，`iter()` 和 `locate(t)` 只给出实际达值时刻。
/// 圆心常值时整域获胜，另用 `pair_attained()` 判断 `infimum_pair()` 所用时刻是否可行。
pub type CircleFeasibleNearest<'a> = PointMinimum<'a,CircleTraversal,3>;

/// 非空行程域的下确界点对及达到最优值的分量。常值目标借用原域。
pub struct PointMinimum<'a,S: Path,const N: usize> {
    pair: ClearanceFeet,
    pub(super) domain: Domain<'a,S>,
    constant: bool,
    points: [Option<S::Parameter>;N],
}

impl<'a> FeasibleNearest<'a> {
    /// 静止路径在开端和内部的几何位置相同。只借用原域枚举实际时刻。
    pub(super) fn constant(domain: Domain<'a>, t: ClearanceParameter, reference: Point) -> Self {
        let source = ClearancePoint::on_segment(domain.path(),t);
        Self { pair:ClearanceFeet::fixed_point(source,reference), domain, constant:true, points:[None;2] }
    }

    /// 只接收已验的极限位置。并列时优先将实际可取位置用作几何见证。
    pub(super) fn limits(
        domain: Domain<'a>, reference: Point, first: (ClearanceParameter,bool),
        second: Option<(ClearanceParameter,bool)>,
    ) -> Self {
        let mut points = [first.1.then_some(first.0),None];
        if let Some((p,true)) = second { points[usize::from(first.1)] = Some(p); }
        let source = ClearancePoint::on_segment(domain.path(),points[0].unwrap_or(first.0));
        Self { pair:ClearanceFeet::fixed_point(source,reference), domain, constant:false, points }
    }
}

impl<'a,S: Circular> PointMinimum<'a,S,3> {
    /// 参考点为圆心，整个非空域获胜。首分量只有开端时仍可给出同值的极限点对。
    pub(super) fn centered(domain: Domain<'a,S>, reference: Point) -> Result<Self> {
        let first = domain.get(0).ok_or_else(rejected)?;
        let t = if first.includes_lower() || !first.includes_upper() { first.lower() } else { first.upper() };
        let source = ClearancePoint::on_circular(domain.path().circular(),t);
        Ok(Self { pair:ClearanceFeet::fixed_point(source,reference), domain, constant:true, points:[None;3] })
    }

    /// 非圆心情形，达到时优先交付一个真实获胜位置。
    pub(super) fn circular(
        domain: Domain<'a,S>, reference: Point, limit: Time, points: [Option<Time>;3],
    ) -> Self {
        let source = ClearancePoint::on_circular(domain.path().circular(),points[0].unwrap_or(limit));
        Self { pair:ClearanceFeet::fixed_point(source,reference), domain, constant:false, points }
    }

    /// 点对所用的特定时刻是否可行。参考点为圆心且首分量两端皆开时取下端极限，
    /// 此时 attained() 为真，pair_attained() 为假，实际可行时刻仍在迭代的分量中。
    pub fn pair_attained(&self) -> bool {
        if self.constant {
            let first = self.domain.get(0).expect("已验首分量存在");
            return first.includes_lower() || first.includes_upper();
        }
        self.attained()
    }
}

impl<S: Path,const N: usize> PointMinimum<'_,S,N> {
    /// 原可行域中是否存在真正达到下确界的时刻。
    pub fn attained(&self) -> bool { !self.is_empty() }

    /// 自持点对，可用 compare_distance_nm 比较下确界。未达到时源点仅为极限位置。
    /// 圆行程另用 pair_attained() 确认所取时刻，圆心参考点可能用开界表示同值距离。
    pub fn infimum_pair(&self) -> ClearanceFeet { self.pair }

    /// 最优解集的极大连通分量数。非常值目标至多两个几何位置，整周可有三个时刻。
    pub fn len(&self) -> usize {
        if self.constant { return self.domain.len(); }
        self.points.iter().flatten().count()
    }

    pub fn is_empty(&self) -> bool { self.len() == 0 }

    /// 按行程顺序返回自持分量，越界返回 None。常值目标原样保留每个开闭界。
    pub fn get(&self, index: usize) -> Option<FeasibleInterval<S::Parameter>> {
        if self.constant { return self.domain.get(index); }
        let p = (*self.points.get(index)?)?;
        Some(FeasibleInterval::clipped((p,true),(p,true)))
    }

    pub fn iter(&self) -> impl ExactSizeIterator<Item=FeasibleInterval<S::Parameter>> + '_ {
        (0..self.len()).map(|i| self.get(i).expect("最优分量已经核验"))
    }
}
