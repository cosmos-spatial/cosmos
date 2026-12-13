//! 为每片保留两端和首末开区间的证据。只有实际出现的内部切点才逐项占用暂存。

use super::{RouteParameter, RoutePiece, RoutePosition, check, collect, hit_boxes};
use crate::arc_profile;
use crate::error::{cancel_at, capacity_error, observe_at, rejected, require};
use crate::region_boolean::WORKING_SET_LIMIT;
use crate::segment_profile::{ClearanceObstacle, ClearanceParameter, ClearanceRule, blocks::Rows, map::Coordinate};
use core::cmp::Ordering::{self, Equal, Greater, Less};
use core::mem::size_of;
use cosmos_foundation::{CancellationToken, ErrorStage, Result};
use cosmos_region_boundary::{arc_profile::CircularSource, route_margin::{self, Ends}};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

#[derive(Clone, Copy)]
pub(super) struct Event {
    pub pos: RoutePosition,
    pub target: u32,
    pub left: Ordering,
    pub at: Ordering,
    pub right: Ordering,
}

#[derive(Clone, Copy)]
pub(super) struct Piece {
    pub ends: [RouteParameter; 2],
    pub candidate: Ends,
    pub start: Ordering,
    pub end: Ordering,
    pub first: [i64; 2],
    pub last: [i64; 2],
}

impl Piece {
    fn new(piece: RoutePiece) -> Result<Self> {
        let ends = match piece {
            RoutePiece::Line(_) => [0, 1].map(|i| RouteParameter::Line(ClearanceParameter(
                cosmos_region_boundary::segment_profile::Parameter::ratio(i, 1),
            ))),
            RoutePiece::Arc(arc) => arc_profile::endpoints(CircularSource::Arc(arc))?.map(RouteParameter::Circular),
            RoutePiece::Circle(t) => arc_profile::endpoints(CircularSource::Traversal(t))?.map(RouteParameter::Circular),
        };
        Ok(Self {
            ends, candidate: Ends::default(), start: Greater, end: Greater, first: [0; 2], last: [0; 2],
        })
    }

    // 每片至多 u32::MAX 个目标，每个出现对只进入这里一次。
    fn admit(&mut self, start: Ordering, first: Ordering, last: Ordering, end: Ordering) -> Result<()> {
        self.candidate.include(start, first, end)?;
        self.start = self.start.min(start);
        self.end = self.end.min(end);
        for (totals, value) in [(&mut self.first, first), (&mut self.last, last)] {
            totals[0] += i64::from(value == Less);
            totals[1] += i64::from(value != Greater);
        }
        Ok(())
    }
}

pub(super) struct Table<'l> {
    pub pieces: BudgetedScratch<'l, Piece>,
    pub events: Rows<'l, Event>,
    words: Option<BudgetedScratch<'l, u32>>,
}

struct Slot<'a, 'l> {
    id: u32,
    target: u32,
    rule: Option<ClearanceRule>,
    piece: &'a mut Piece,
    events: &'a mut Rows<'l, Event>,
}

impl Slot<'_, '_> {
    fn append<K>(
        &mut self, knots: &[K], read: impl Fn(&K) -> (RouteParameter, Ordering, Option<Ordering>),
    ) -> Result<()> {
        require((2..=usize::from(u8::MAX)).contains(&knots.len()))?;
        let end = knots.len() - 1;
        let position = |parameter| RoutePosition { piece: self.id, parameter };
        let tag = |value| -> Result<_> {
            let Some(rule) = self.rule else { return Ok(value); };
            let label = cosmos_region_boundary::segment_profile::qualify(value, rule);
            super::rules_check::label(value, rule, label)?;
            Ok(label)
        };
        let (lo, start, first) = read(&knots[0]);
        let (hi, finish, none) = read(&knots[end]);
        require(none.is_none())?;
        check::same(position(self.piece.ends[0]), position(lo))?;
        check::same(position(self.piece.ends[1]), position(hi))?;
        let first = first.ok_or_else(rejected)?;
        let mut left = first;
        let begin = self.events.len();
        for knot in &knots[1..end] {
            let (parameter, at, after) = read(knot);
            let right = after.ok_or_else(rejected)?;
            self.events.append(Event {
                pos: position(parameter), target: self.target,
                left: tag(left)?, at: tag(at)?, right: tag(right)?,
            })?;
            left = right;
        }
        // 覆盖包括被更小裕量完全遮蔽的切点，不能只靠末区间计数发现遗漏。
        require(begin.checked_add(knots.len() - 2) == Some(self.events.len()))?;
        for j in 1..end {
            let e = self.events.get(begin + (j - 1))?;
            let (parameter, at, after) = read(&knots[j]);
            check::same(e.pos, position(parameter))?;
            require(e.target == self.target && e.at == tag(at)?)?;
            require(e.right == tag(after.ok_or_else(rejected)?)?)?;
            require(e.left == tag(read(&knots[j - 1]).2.ok_or_else(rejected)?)?)?;
        }
        let last = read(&knots[end - 1]).2.ok_or_else(rejected)?;
        require(left == last)?;
        self.piece.admit(tag(start)?, tag(first)?, tag(last)?, tag(finish)?)
    }
}

/// @brief 顺序消费已验局部表，首尾和开区间只保留每片的汇总，按原出现号保存内部行为。
/// @pre 原路径和目标均已验，非空，原号各适合 u32。两类单对独占复用同一次数值暂存。
/// @post 只有闭盒对全部核销才交出表。失败或取消释放本次的所有块。
/// @complexity L 个来源、B 个盒对、J 个内部出现，时间 O((L+B) log(L+1)+J)，暂存 O(L+J)。
pub(super) fn collect_events<'l>(
    pieces: &[RoutePiece], targets: &[ClearanceObstacle], ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<Table<'l>> {
    collect_with_rules(pieces, targets, None, ledger, cancel)
}

/// 同一次单对核对后保留全部切点。规则只作用于当前原目标的私有归并标签。
pub(super) fn collect_with_rules<'l>(
    pieces: &[RoutePiece], targets: &[ClearanceObstacle], rules: Option<&[ClearanceRule]>,
    ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<Table<'l>> {
    let mut states = BudgetedScratch::try_allocate(ledger, pieces.len())?;
    for &piece in pieces {
        observe_at(cancel, ErrorStage::CandidateConstruction)?;
        states.push(Piece::new(piece)?)?;
    }
    // 上界仅限制最后一个块的容量，不按两批长度乘积预留。真实准入由同一账目决定。
    let limit = usize::try_from(WORKING_SET_LIMIT).map_err(|_| capacity_error())? / size_of::<Event>();
    let mut events = Rows::new(ledger, limit);
    let mut words = None;
    hit_boxes::visit(pieces, targets, ledger, cancel, |[i, j]| {
        observe_at(cancel, ErrorStage::CandidateConstruction)?;
        let mut slot = Slot {
            id: u32::try_from(i).map_err(|_| capacity_error())?,
            target: u32::try_from(j).map_err(|_| capacity_error())?,
            rule: rules.map(|r| r.get(j).copied().ok_or_else(rejected)).transpose()?,
            piece: states.as_mut_slice().get_mut(i).ok_or_else(rejected)?,
            events: &mut events,
        };
        collect::with_profile(pieces[i], targets[j], &mut words, ledger, cancel, &mut slot,
            |slot, knots| slot.append(knots, |k| (RouteParameter::Line(k.parameter()), k.at(), k.after())),
            |slot, knots| slot.append(knots, |k| (RouteParameter::Circular(k.parameter()), k.at(), k.after())),
        ).map_err(cancel_at(ErrorStage::CandidateConstruction))
    })?;
    Ok(Table { pieces: states, events, words })
}

impl<'l> Table<'l> {
    /// 只有精确分段会产生内部切点，故同片比较时已有数值区。按各类参数只借所需前缀。
    pub fn compare(&mut self, a: Event, b: Event, cancel: CancellationToken<'_>) -> Result<Ordering> {
        let order = a.pos.piece.cmp(&b.pos.piece);
        if order != Equal { return Ok(order); }
        let w = self.words.as_mut().ok_or_else(rejected)?.as_mut_slice();
        match (a.pos.parameter, b.pos.parameter) {
            (RouteParameter::Line(x), RouteParameter::Line(y)) => {
                x.compare_in(y, w.get_mut(..ClearanceParameter::words()?).ok_or_else(rejected)?, cancel)
            }
            (RouteParameter::Circular(x), RouteParameter::Circular(y)) => {
                let n = arc_profile::ArcClearanceParameter::words()?;
                x.compare_in(y, w.get_mut(..n).ok_or_else(rejected)?, cancel)
            }
            _ => Err(rejected()),
        }
    }

    pub fn order(&mut self, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>)
        -> Result<BudgetedScratch<'l, usize>> {
        route_margin::order(self.events.len(), |i, j| {
            let (a, b) = (self.events.get(i)?, self.events.get(j)?);
            Ok(self.compare(a, b, cancel)?.then(a.target.cmp(&b.target)))
        }, ledger, cancel).map_err(cancel_at(ErrorStage::CandidateConstruction))
    }
}
