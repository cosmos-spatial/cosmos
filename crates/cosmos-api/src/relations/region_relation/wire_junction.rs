//! 只读投影原轮廓真实邻接及材料归属。
use super::{RegionComponentLocation as Hit, WireSourceOrder, WireSourceTransition as Transition};
use core::ops::Range;

/// 原轮廓的一个有向接点。行号属于经过目录，可回读曲段、来源及共边材料侧。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WireSourceJunction<'a> {
    /// 入行号。开放起点没有入行。
    pub incoming: Option<usize>,
    /// 出行号。开放终点没有出行。
    pub outgoing: Option<usize>,
    /// 入行开部的归属。
    pub before: Option<Hit<'a>>,
    /// 接点自身的归属，边界点保留全部命中原边。
    pub at: Hit<'a>,
    /// 出行开部的归属。
    pub after: Option<Hit<'a>>,
    pub kind: Transition,
}

impl WireSourceOrder<'_> {
    /// O(1) 读取整条原轮廓的经过行号。范围不重复闭合接缝，越界返回 None。
    pub fn contour_range(&self, contour: usize) -> Option<Range<usize>> {
        let ids = self.partition().wire().contour_source_range(contour)?;
        let first = self.source_range(ids.start)?;
        let last = self.source_range(ids.end.checked_sub(1)?)?;
        Some(first.start..last.end)
    }

    /// 按原轮廓实际邻接读取经过 i 的起点，无前驱时为 Start。越界返回 None。
    /// 时间随轮廓数和声明数对数增长，接点原边只借用至当前对象释放。
    pub fn junction_before(&self, i: usize) -> Option<WireSourceJunction<'_>> { self.before(i) }

    /// 读经过 i 的终点，开放末端为 End。与后继的起点共享相同的接点语义。
    pub fn junction_after(&self, i: usize) -> Option<WireSourceJunction<'_>> { self.after(i) }
}

impl crate::WireVisitReport {
    /// O(1) 查原轮廓的连续经过范围，闭合时不重复接缝。
    pub fn contour_range(&self, contour: usize) -> Option<Range<usize>> {
        let (ids, _) = self.contour(contour)?;
        let first = self.source_range(ids.start)?;
        let last = self.source_range(ids.end.checked_sub(1)?)?;
        Some(first.start..last.end)
    }

    /// 按原轮廓实际邻接读取经过 i 的起点，无前驱时为 Start。越界返回 None。
    /// 时间随轮廓数和声明数对数增长，接点原边只借用至当前对象释放。
    pub fn junction_before(&self, i: usize) -> Option<WireSourceJunction<'_>> { self.before(i) }

    /// 读经过 i 的终点，开放末端为 End。与后继的起点共享相同的接点语义。
    pub fn junction_after(&self, i: usize) -> Option<WireSourceJunction<'_>> { self.after(i) }
}

// 两种读法只在查找来源邻接与实际行时分派。材料接点由相同的有向规则判定。
pub(super) trait DirectedRows {
    /// 同一来源的冻结目录只由绑定它的包装调用。空范围的点取出行起点，仅开放终点取入行。
    /// 整圈必须从位置零开始，缺少接缝点的整周保留为两端都开的区间。
    fn run_at(&self, runs: &cosmos_region_boundary_checker::PublishedWireSourceRuns<'_>, i: usize)
        -> Option<super::WireSourceRun<'_>>
    {
        use super::WireSourceRun;
        let [a, b] = runs.cells(i)?;
        let rows = runs.rows();
        let [first, tail] = runs.row_ranges(i)?;
        if first.is_empty() {
            let at = if first.start == rows.end {
                self.after(first.start.checked_sub(1)?)?
            } else {
                self.before(first.start)?
            };
            return Some(WireSourceRun::Point { at });
        }
        if runs.is_closed() && a == 0 && first.end == rows.end {
            return Some(WireSourceRun::Cycle { rows });
        }
        let second = (!tail.is_empty()).then_some(tail);
        Some(WireSourceRun::Span { first, second, start_included: a % 2 == 0, end_included: b % 2 == 0 })
    }

    fn original(&self, id: usize) -> Option<crate::WireSource>;
    fn rows(&self, id: usize) -> Option<Range<usize>>;
    fn visit(&self, i: usize) -> Option<crate::WireSourceVisit<'_>>;

    /// @brief 读取经过 i 的有向起点。片内接上一行，跨片按显式前驱接续。
    /// @post 开放起点没有前驱，即使坐标与终点重合。越界返回 None。
    /// @complexity C 条轮廓、J 条来源声明。O(log(C+1)+log(J+1)) 时间，常数空间。
    /// @thread_safety 只读借用经过表，接点的原边切片仅随借用有效。
    fn before(&self, i: usize) -> Option<WireSourceJunction<'_>> {
        let visit = self.visit(i)?;
        let incoming = if i > self.rows(visit.source)?.start {
            Some(i - 1)
        } else {
            match self.original(visit.source)?.previous {
                Some(id) => Some(self.rows(id)?.end.checked_sub(1)?),
                None => None,
            }
        };
        let before = match incoming {
            Some(j) => Some(self.visit(j)?.location),
            None => None,
        };
        let at = visit.endpoints[0];
        let kind = before.map_or(Transition::Start, |prev| transition(prev, at, visit.location));
        Some(WireSourceJunction { incoming, outgoing: Some(i), before, at, after: Some(visit.location), kind })
    }

    /// @brief 读取经过 i 的有向终点。仅在闭合末端回到该轮廓首行。
    /// @post 若有后继 j，结果与 junction_before(j) 一致。越界返回 None。
    /// @complexity 时间与 junction_before 相同，无分配，不遍历接点原边。
    /// @thread_safety 只读借用经过表，无额外状态。
    fn after(&self, i: usize) -> Option<WireSourceJunction<'_>> {
        let visit = self.visit(i)?;
        let next = i.checked_add(1)?;
        let outgoing = if next < self.rows(visit.source)?.end {
            Some(next)
        } else {
            match self.original(visit.source)?.next {
                Some(id) => Some(self.rows(id)?.start),
                None => None,
            }
        };
        let after = match outgoing {
            Some(j) => Some(self.visit(j)?.location),
            None => None,
        };
        let at = visit.endpoints[1];
        let kind = after.map_or(Transition::End, |next| transition(visit.location, at, next));
        Some(WireSourceJunction { incoming: Some(i), outgoing, before: Some(visit.location), at, after, kind })
    }
}

impl DirectedRows for WireSourceOrder<'_> {
    fn original(&self, id: usize) -> Option<crate::WireSource> { self.partition().wire().source(id) }
    fn rows(&self, id: usize) -> Option<Range<usize>> { self.source_range(id) }
    fn visit(&self, i: usize) -> Option<crate::WireSourceVisit<'_>> { self.get(i) }
}

impl DirectedRows for crate::WireVisitReport {
    fn original(&self, id: usize) -> Option<crate::WireSource> { self.source(id) }
    fn rows(&self, id: usize) -> Option<Range<usize>> { self.source_range(id) }
    fn visit(&self, i: usize) -> Option<crate::WireSourceVisit<'_>> { self.get(i) }
}

/// 两侧存在时，非边界接点有同一开分量内的邻域。真边接触必须比较开分量，
/// 两个不同开内部可能仅在此点相接，并因此属于同一闭材料。
fn transition(before: Hit<'_>, at: Hit<'_>, after: Hit<'_>) -> Transition {
    use Hit::{Boundary, Complement, Interior};
    if !matches!(at, Boundary { .. }) { return Transition::Continue; }
    match (before, after) {
        (Boundary { .. }, Boundary { .. }) => Transition::FollowBoundary,
        (Boundary { .. }, _) => Transition::EndBoundary,
        (_, Boundary { .. }) => Transition::BeginBoundary,
        (Complement { .. }, Interior { .. }) => Transition::Enter,
        (Interior { .. }, Complement { .. }) => Transition::Exit,
        (Interior { interior: a, .. }, Interior { interior: b, .. }) => {
            if a == b { Transition::InteriorContact } else { Transition::InteriorChange }
        }
        (Complement { complement: a }, Complement { complement: b }) => {
            if a == b { Transition::ComplementContact } else { Transition::ComplementChange }
        }
    }
}
