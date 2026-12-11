use super::{
    NearestArc, polar, result::NearestMaterial, store::{Key, Store}, support::Support,
    super::{RegionPoint, line_projection::{arena::write_value, scalar::{Numbers, Value, identical_value}}},
};
use crate::error::{observe, rejected, require};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{ArcDirection, try_sort};
use cosmos_runtime::ResourceLedger;
use core::cmp::Ordering::{Equal, Greater, Less};

const ENTER: usize = 0;
const LEAVE: usize = 1;
const ISOLATED: usize = 2;

#[derive(Clone, Copy)]
struct Event {
    point: Key,
    role: usize,
    side: usize,
}

/// 独立核验圆上开覆盖深度与各闭事件是否相等。原边的相邻弧只在共同端点处消去事件。
/// 不依赖构造的弧归并、孤立点去重结果或原见证次序。
pub(super) struct Certificate<'l> {
    words: Store<'l, u32>,
    events: Store<'l, Event>,
    initial: [usize; 2],
}

impl<'l> Certificate<'l> {
    pub(super) fn new(ledger: &'l ResourceLedger) -> Result<Self> {
        Ok(Self { words: Store::new(ledger)?, events: Store::new(ledger)?, initial: [0; 2] })
    }

    pub(super) fn clear(&mut self) {
        self.words.clear();
        self.events.clear();
        self.initial = [0; 2];
    }

    pub(super) fn source(
        &mut self, support: Support<'_>, center: [Value<'_>; 2], numbers: &mut Numbers<'_, '_>,
    ) -> Result<()> {
        match support {
            Support::Point(p) => self.event(p, ISOLATED, 0, numbers.cancel),
            Support::Arc { endpoints: [a, b], direction: ArcDirection::Counterclockwise } =>
                self.arc([a, b], 0, center, numbers),
            Support::Arc { endpoints: [a, b], direction: ArcDirection::Clockwise } =>
                self.arc([b, a], 0, center, numbers),
        }
    }

    fn event(&mut self, p: [Value<'_>; 2], role: usize, side: usize, cancel: CancellationToken<'_>) -> Result<()> {
        let point = self.words.append(cancel, |writer| {
            for value in p { write_value(writer, value)?; }
            Ok(())
        })?;
        self.events.push(Event { point, role, side }, cancel)
    }

    fn arc(
        &mut self, [a, b]: [[Value<'_>; 2]; 2], side: usize, center: [Value<'_>; 2], numbers: &mut Numbers<'_, '_>,
    ) -> Result<()> {
        let order = polar::compare(a, b, center, numbers)?;
        require(order != Equal)?;
        if order == Greater {
            // 初始覆盖深度取正横轴之前的开邻域。跨轴弧的终点可正好在轴上。
            self.initial[side] += 1;
        }
        self.event(a, ENTER, side, numbers.cancel)?;
        self.event(b, LEAVE, side, numbers.cancel)
    }

    /// @brief 认证冻结结果恰为同一最近圆上的原等值见证闭并。
    /// @pre 原等值片已用实际已发布边核对。它们的开弧内部互不重叠。
    /// @post 实际开弧覆盖、闭端点、未覆盖孤点及最大性均匹配，且各组次序严格。
    /// @complexity O(T log(T+1)) 次精确比较，O(T) 编号及实际幅值暂存，T 为原和实际见证总量。
    pub(super) fn verify(
        &mut self, actual: &NearestMaterial<'_>, q: [Value<'_>; 2], numbers: &mut Numbers<'_, '_>,
    ) -> Result<()> {
        let mut previous = None;
        for point in actual.points() {
            let point = point.0.map(Into::into);
            if let Some(prev) = previous { require(polar::compare(prev, point, q, numbers)? == Less)?; }
            self.event(point, ISOLATED, 1, numbers.cancel)?;
            previous = Some(point);
        }
        let mut previous = None;
        for arc in actual.arcs() {
            match arc {
                NearestArc::Circle => {
                    require(actual.arc_count() == 1)?;
                    self.initial[1] = 1;
                }
                NearestArc::Arc { start, end } => {
                    let [start, end] = [start, end].map(|p| p.0.map(Into::into));
                    if let Some(prev) = previous { require(polar::compare(prev, start, q, numbers)? == Less)?; }
                    self.arc([start, end], 1, q, numbers)?;
                    previous = Some(start);
                }
            }
        }

        require(self.initial[0] == self.initial[1] && self.initial[0] <= 1)?;
        let words = &self.words;
        let read = |event: Event| -> Result<RegionPoint<'_>> { words.read(event.point).point() };
        let compare = |a: RegionPoint<'_>, b: RegionPoint<'_>, numbers: &mut Numbers<'_, '_>| {
            polar::compare(a.0.map(Into::into), b.0.map(Into::into), q, numbers)
        };
        let events = self.events.as_mut_slice();
        try_sort(events, |&a, &b| compare(read(a)?, read(b)?, numbers))?;
        let mut depth = self.initial[0];
        let mut first = 0;
        while first < events.len() {
            observe(numbers.cancel)?;
            let anchor = read(events[first])?;
            let mut counts = [[0usize; 3]; 2];
            let mut next = first;
            while let Some(&event) = events.get(next) {
                let point = read(event)?;
                if compare(anchor, point, numbers)? != Equal { break; }
                // 圆上极角比较可忽略一轴，实际载荷仍须逐规范分量与原几何吻合。
                same_point(anchor, point.0.map(Into::into), numbers.cancel)?;
                counts[event.side][event.role] += 1;
                next += 1;
            }
            let [[enter, leave, isolated], [a_enter, a_leave, a_isolated]] = counts;
            require(enter <= 1 && leave <= 1 && a_enter + a_leave <= 1)?;
            let raw_after = depth.checked_sub(leave).ok_or_else(rejected)? + enter;
            let actual_after = depth.checked_sub(a_leave).ok_or_else(rejected)? + a_enter;
            require(raw_after == actual_after && raw_after <= 1)?;
            // 对该角的闭覆盖包括真正起点和终点。原孤点只有在两侧开覆盖皆空时保留。
            require(a_isolated == usize::from(isolated > 0 && depth == 0 && raw_after == 0))?;
            depth = raw_after;
            first = next;
        }
        require(depth == self.initial[0])
    }
}

pub(super) fn same_point(actual: RegionPoint<'_>, expected: [Value<'_>; 2], cancel: CancellationToken<'_>) -> Result<()> {
    for (a, b) in actual.0.into_iter().zip(expected) {
        require(identical_value(a.into(), b, cancel)?)?;
    }
    Ok(())
}

pub(super) fn control() -> u64 {
    core::mem::size_of::<([Certificate<'_>; 3], [Store<'_, Event>; 4], [Event; 16],
        [RegionPoint<'_>; 10], [NearestArc<'_>; 6], [Value<'_>; 18], [usize; 24])>() as u64
}
