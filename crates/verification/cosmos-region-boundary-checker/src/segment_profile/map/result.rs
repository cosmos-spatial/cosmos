use super::{codec, path::Path};
use super::super::ClearanceParameter;
use core::cmp::Ordering::{self, Equal, Greater, Less};
use cosmos_memory::SharedBuffer;
use cosmos_pointset_checker::Point;
use cosmos_support_checker::DirectedFragment;
pub use cosmos_region_boundary::ClearanceSupport;
pub use cosmos_region_boundary::arc_profile::CircleTraversal;

/// 同坐标系中的一个闭目标与自身的整纳米阈值。原切片中的每个位置单独计数。
#[derive(Clone, Copy)]
pub struct ClearanceTarget {
    pub fragment: DirectedFragment,
    pub threshold_nm: u32,
}

/// 按一个原目标位置解释的点、片段或整圆圆周，阈值以整纳米计。
#[derive(Clone, Copy)]
pub struct ClearanceObstacle {
    pub support: ClearanceSupport,
    pub threshold_nm: u32,
}

impl From<ClearanceTarget> for ClearanceObstacle {
    fn from(target: ClearanceTarget) -> Self {
        Self { support: ClearanceSupport::Fragment(target.fragment), threshold_nm: target.threshold_nm }
    }
}

/// 任一参数点或开区间上全部目标的三态数量。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ClearanceCounts {
    pub(super) total: u32,
    pub(super) less: u32,
    pub(super) equal: u32,
}

impl ClearanceCounts {
    pub fn less(self) -> u32 { self.less }
    pub fn equal(self) -> u32 { self.equal }
    pub fn greater(self) -> u32 { self.total - self.less - self.equal }

    /// 最小的「距离减该目标阈值」与零的比较。无目标时没有最小值。
    /// 即使存在恰好等于阈值的来源，只要另有严格小于的来源，结果仍为 Less。
    pub fn minimum_margin(self) -> Option<Ordering> {
        if self.total == 0 { return None; }
        Some(if self.less > 0 { Less } else if self.equal > 0 { Equal } else { Greater })
    }
}

/// 原切片中的目标序号、切点上的比较和右侧开区间的比较。末点没有后继。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ClearanceChange {
    pub index: u32,
    pub at: Ordering,
    pub after: Option<Ordering>,
}

/// 一个精确参数上的全部变化。未列出的来源在此点和右侧沿用前一开区间的状态。
#[derive(Clone, Copy)]
pub struct ClearanceEvent<'a, P = ClearanceParameter> {
    pub(super) parameter: P,
    pub(super) at: ClearanceCounts,
    pub(super) after: Option<ClearanceCounts>,
    pub(super) changes: &'a [u64],
}

impl<'a, P: Copy> ClearanceEvent<'a, P> {
    pub fn parameter(self) -> P { self.parameter }
    pub fn at(self) -> ClearanceCounts { self.at }
    pub fn after(self) -> Option<ClearanceCounts> { self.after }

    /// 按原位置递增。首末组列全目标；内部组仅列该位置发生变化的目标。
    pub fn changes(self) -> impl ExactSizeIterator<Item = ClearanceChange> + Clone + 'a {
        self.changes.iter().map(|&word| codec::change(word).expect("变动已核验"))
    }
}

/// 借用输入、受控工作集峰值及结果的实际申请量，单位均为字节。
#[derive(Clone, Copy, Debug)]
pub struct ClearanceMapCost {
    pub borrowed_bytes: u64,
    pub peak_controlled_bytes: u64,
    pub result_allocation_bytes: u64,
}

/// 按精确参数递增的多目标净距分段。冻结结果不借输入，原序号由本次目标切片解释。
/// 读取单组为 O(1)，顺序读取全部组及其变动为 O(H+K)，读取不申请存储。
pub struct ClearanceMap<S = [Point; 2]> {
    pub(super) source: S,
    pub(super) targets: u32,
    pub(super) groups: usize,
    pub(super) words: SharedBuffer<u64>,
    pub(super) cost: ClearanceMapCost,
}

impl<S: Path> ClearanceMap<S> {
    pub fn source(&self) -> S { self.source }
    pub fn target_count(&self) -> u32 { self.targets }
    pub fn cost(&self) -> ClearanceMapCost { self.cost }
    /// 组数包括行程的首末点，空批仍有两个端点。
    pub fn len(&self) -> usize { self.groups }
    pub fn is_empty(&self) -> bool { self.groups == 0 }

    pub fn get(&self, index: usize) -> Option<ClearanceEvent<'_, S::Parameter>> {
        codec::event::<S>(self.words.as_slice(), self.groups, self.targets, index)
    }

    pub fn iter(&self) -> impl ExactSizeIterator<Item = ClearanceEvent<'_, S::Parameter>> {
        (0..self.groups).map(|i| self.get(i).expect("分组已核验"))
    }
}

/// 按原有向源弧行程排列的多目标净距分段。
/// `iter()` 依序给出事件，`locate(t)` 接受原图半角参数，`feasible` 或 `feasible_by_group` 求解可行域。
pub type ArcClearanceMap = ClearanceMap<DirectedFragment>;
/// 弧源的一个精确事件。`parameter()` 给出时刻，`at()` 和 `after()` 分别给出本点和后继开区间的计数。
/// `changes()` 按原始目标编号列出变动。
pub type ArcClearanceEvent<'a> = ClearanceEvent<'a, crate::arc_profile::ArcClearanceParameter>;

/// 有向直段的净距图。用 `get(i)`、`iter()` 读取事件，`locate(t)` 查原段参数位置。
/// 用 `feasible` 或 `feasible_by_group` 取得满足所有条件的时刻。
pub type SegmentMap = ClearanceMap<[Point; 2]>;
/// 直段的一个精确事件。`parameter()` 为原段比例，`at()` 为事件计数，`after()` 为后继开区间计数。
/// `changes()` 按原始目标编号列出变动。
pub type SegmentEvent<'a> = ClearanceEvent<'a, ClearanceParameter>;

/// 恰走一整周的有向行程。首点与末点几何同位，仍是独立的两组。
/// 用 `iter()` 顺序读事件，`locate(t)` 精确定位，`feasible` 或 `feasible_by_group` 求可行时刻。
pub type CircleClearanceMap = ClearanceMap<CircleTraversal>;
