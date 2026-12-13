use super::super::{ClearanceMap, ClearanceParameter, map::Path};
use crate::arc_profile::ArcClearanceParameter;
use core::ops::Bound::{self, Excluded, Included};
use cosmos_pointset_checker::Point;
use cosmos_support_checker::DirectedFragment;
use cosmos_memory::SharedBuffer;

/// 对同一参数施加全部净距条件后的极大连通分量，按行程递增排列。
/// 只读借用原分段，不保留规则切片。每个区间均可单独按值取走。
pub struct FeasibleParameters<'m, S = [Point; 2]> {
    pub(super) map: &'m ClearanceMap<S>,
    pub(super) runs: SharedBuffer<u64>,
}

impl<S: Path> FeasibleParameters<'_, S> {
    pub fn len(&self) -> usize { self.runs.len() / 2 }
    pub fn is_empty(&self) -> bool { self.runs.is_empty() }

    /// 行程下确界。空集返回 None，Included 表示最小值达到，Excluded 表示只能逼近。
    pub fn infimum(&self) -> Option<Bound<S::Parameter>> {
        Some(self.get(0)?.lower_bound())
    }

    /// 行程上确界。空集返回 None，Included 表示最大值达到，Excluded 表示只能逼近。
    pub fn supremum(&self) -> Option<Bound<S::Parameter>> {
        Some(self.get(self.len().checked_sub(1)?)?.upper_bound())
    }

    /// O(1) 读取一段。编号越界时返回 None。首段左端为下确界，仅在左闭时取得。
    pub fn get(&self, index: usize) -> Option<FeasibleInterval<S::Parameter>> {
        let words = self.runs.as_slice().get(index.checked_mul(2)?..)?;
        let [first, last, ..] = *words else { return None; };
        let low = usize::try_from(first / 2).ok()?;
        let high = usize::try_from(last.div_ceil(2)).ok()?;
        Some(FeasibleInterval {
            lower: self.map.get(low)?.parameter(), upper: self.map.get(high)?.parameter(),
            includes_lower: first % 2 == 0, includes_upper: last % 2 == 0,
        })
    }

    pub fn iter(&self) -> impl ExactSizeIterator<Item = FeasibleInterval<S::Parameter>> + '_ {
        (0..self.len()).map(|i| self.get(i).expect("连续分量已核验"))
    }
}

/// 非空精确参数区间。孤立点的两个端点相等且都包含。无借用，可脱离原图保存。
#[derive(Clone, Copy, Debug)]
pub struct FeasibleInterval<P = ClearanceParameter> {
    lower: P,
    upper: P,
    includes_lower: bool,
    includes_upper: bool,
}

impl<P: Copy> FeasibleInterval<P> {
    pub(in crate::segment_profile) fn clipped(lower: (P,bool), upper: (P,bool)) -> Self {
        Self { lower: lower.0, upper: upper.0, includes_lower: lower.1, includes_upper: upper.1 }
    }

    pub(super) fn lower_bound(self) -> Bound<P> {
        if self.includes_lower { Included(self.lower) } else { Excluded(self.lower) }
    }

    pub(super) fn upper_bound(self) -> Bound<P> {
        if self.includes_upper { Included(self.upper) } else { Excluded(self.upper) }
    }

    pub fn lower(self) -> P { self.lower }
    pub fn upper(self) -> P { self.upper }
    pub fn includes_lower(self) -> bool { self.includes_lower }
    pub fn includes_upper(self) -> bool { self.includes_upper }
}

/// 同一有向弧上的极大连续可行分量，借用原图。
/// 用 `get(i)` 或 `iter()` 读取分量。`within(lower, upper)` 按原图限制时段，
/// `locate(t)` 只命中可行时刻，`nearest_to(point)` 求离指定点最近的全部可行时刻。
pub type ArcFeasibleParameters<'m> = FeasibleParameters<'m, DirectedFragment>;
/// 原行程上的可行区间。端点使用各自图号和图内参数。
/// `lower()`、`upper()` 给出端点，`includes_lower()`、`includes_upper()` 给出包含性。
/// `simplest_ratio(max_denominator)` 用正 u64 上限选取图内半角正切为有理数的时刻。
pub type ArcFeasibleInterval = FeasibleInterval<ArcClearanceParameter>;

/// 原有向直段的全部可行分量。用 `get(i)` 或 `iter()` 读取，`within(lower, upper)` 限定窗口。
/// `locate(t)` 回查可行位置，`nearest_to(point)` 求距离下确界和达值时刻，
/// `step_ranges(q)` 给出参数为 k/q 的全部可行步号段。
pub type SegmentParameters<'m> = FeasibleParameters<'m, [Point; 2]>;
/// 原直段上的单个非空参数区间。用 `lower()`、`upper()` 及 `includes_lower()`、`includes_upper()` 读取边界。
/// `steps(q)` 固定分母求步号，`simplest_ratio(max_denominator)` 在正 u32 上限内选最简分数。
/// 两者返回的 `None` 均不表示连续区间为空。
pub type SegmentInterval = FeasibleInterval<ClearanceParameter>;

/// 沿有向整圆走一周的可行集。出发与返回分别作为两个参数端点。
/// `get(i)` 和 `iter()` 按行程次序读取，`within(lower, upper)` 不自动回绕。
/// `locate(t)` 回查可行位置，`nearest_to(point)` 保留同位的不同达值时刻。
pub type CircleFeasibleParameters<'m> =
    FeasibleParameters<'m, cosmos_region_boundary::arc_profile::CircleTraversal>;
