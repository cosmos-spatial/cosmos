//! 经端点资格检查后，规范区间次序及闭支撑包含判断。
use crate::{
    ArcDirection, CandidatePoints, ExactCoordinate, PointInput, RationalCircleInput,
    overlap_preflight::invalid,
    segment_order::{circular, lexical},
    selection::select,
    storage::chunks,
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_numeric::{QuadraticComparisonCapacity, QuadraticRef};
use core::cmp::Ordering;

pub(crate) struct LineInterval<'a, 'n, 'd> {
    pub(crate) lo: PointInput<'a, 'n, 'd>,
    pub(crate) hi: PointInput<'a, 'n, 'd>,
}

impl<'a, 'n, 'd> LineInterval<'a, 'n, 'd> {
    /// 端点已核实关联同一直线；按字典序规范非零区间并拒绝退化。
    pub(crate) fn new(
        [a, b]: [PointInput<'a, 'n, 'd>; 2],
        workspace: &mut [u32],
        capacity: &QuadraticComparisonCapacity,
        cancel: CancellationToken<'_>,
    ) -> Result<Self> {
        match lexical(a, b, workspace, capacity, cancel)? {
            Ordering::Less => Ok(Self { lo: a, hi: b }),
            Ordering::Greater => Ok(Self { lo: b, hi: a }),
            Ordering::Equal => Err(invalid()),
        }
    }

    /// 候选已在原直线上；两个精确比较裁决闭区间成员。
    pub(crate) fn contains(
        &self,
        point: PointInput<'_, '_, '_>,
        workspace: &mut [u32],
        capacity: &QuadraticComparisonCapacity,
        cancel: CancellationToken<'_>,
    ) -> Result<bool> {
        Ok(
            lexical(self.lo, point, workspace, capacity, cancel)? != Ordering::Greater
                && lexical(point, self.hi, workspace, capacity, cancel)? != Ordering::Greater,
        )
    }
}

pub(crate) struct ArcInterval<'a, 'n, 'd> {
    circle: RationalCircleInput<'a, 'n, 'd>,
    start: PointInput<'a, 'n, 'd>,
    end: PointInput<'a, 'n, 'd>,
    crosses_cut: bool,
}

impl<'a, 'n, 'd> ArcInterval<'a, 'n, 'd> {
    /// 端点已核实关联同一正半径圆；CW 交换起止，比较同时拒绝同端点。
    pub(crate) fn new(
        [a, b]: [PointInput<'a, 'n, 'd>; 2],
        circle: RationalCircleInput<'a, 'n, 'd>,
        direction: ArcDirection,
        workspace: &mut [u32],
        capacity: &QuadraticComparisonCapacity,
        cancel: CancellationToken<'_>,
    ) -> Result<Self> {
        let (start, end) = match direction {
            ArcDirection::Counterclockwise => (a, b),
            ArcDirection::Clockwise => (b, a),
        };
        let order = circular(start, end, circle.h, circle.k, workspace, capacity, cancel)?;
        if order == Ordering::Equal {
            return Err(invalid());
        }
        Ok(Self {
            circle,
            start,
            end,
            crosses_cut: order == Ordering::Greater,
        })
    }

    /// 候选已在原圆上；从右极值排序，跨切口使用闭区间并。
    pub(crate) fn contains(
        &self,
        point: PointInput<'_, '_, '_>,
        workspace: &mut [u32],
        capacity: &QuadraticComparisonCapacity,
        cancel: CancellationToken<'_>,
    ) -> Result<bool> {
        let (h, k) = (self.circle.h, self.circle.k);
        let sp = circular(self.start, point, h, k, workspace, capacity, cancel)?;
        let pt = circular(point, self.end, h, k, workspace, capacity, cancel)?;
        Ok(if self.crosses_cut {
            sp != Ordering::Greater || pt != Ordering::Greater
        } else {
            sp != Ordering::Greater && pt != Ordering::Greater
        })
    }
}

/// 构造点先建立受检二次视图，再复用独占工作区筛选；拒绝发生在完整交付前。
/// 筛选固定至多两点，比较和根分类精确，L 为比较数值位长，O(L³) 时间/O(L) 工作。
pub(crate) fn filter<'o>(
    candidates: CandidatePoints<'o>,
    workspace: &mut [u32],
    capacity: &QuadraticComparisonCapacity,
    cancel: CancellationToken<'_>,
    mut contains: impl FnMut(PointInput<'_, '_, '_>, &mut [u32]) -> Result<bool>,
) -> Result<CandidatePoints<'o>> {
    select(candidates, |point| {
        let x = view(point.x(), workspace, capacity, cancel)?;
        let y = view(point.y(), workspace, capacity, cancel)?;
        contains(PointInput { x: &x, y: &y }, workspace)
    })
}

pub(crate) fn view<'s, 'o>(
    coordinate: &'s ExactCoordinate<'o>,
    workspace: &mut [u32],
    capacity: &QuadraticComparisonCapacity,
    cancel: CancellationToken<'_>,
) -> Result<QuadraticRef<'s, 'o, 'o>> {
    let [s, r, c] = chunks::<3>(workspace, capacity.workspace_capacity().limb_capacity());
    coordinate.quadratic_view(s, r, c, cancel)
}
