use super::pieces::Piece;
use crate::{error::{observe, rejected, require}, publication::payload::Payload};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_region_boundary::{RegionComponentKind::{Hole, Interior}, cross_profile::{Contour, Curve, ProfileSide}, window_clip::ClipRational as Q};

struct Material {
    end: Q,
    interiors: [usize; 2],
    joined: bool,
    opening: Option<(usize, bool)>,
}

pub(super) struct Verifier<'a> {
    pieces: [&'a [Piece]; 4],
    used_to: [Option<Q>; 4],
    data: &'a Payload<'a>,
    seen: &'a mut [u8],
    active: Option<Material>,
}

impl<'a> Verifier<'a> {
    pub fn new(sorted: &'a [Piece], data: &'a Payload<'a>, seen: &'a mut [u8]) -> Self {
        let mut rest = sorted;
        let pieces = core::array::from_fn(|lane| {
            let count = rest.partition_point(|piece| piece.lane == lane);
            let (head, tail) = rest.split_at(count);
            rest = tail;
            head
        });
        Self { pieces, used_to: [None; 4], data, seen, active: None }
    }

    pub fn check_pair(
        &mut self, [mut lo, end]: [Q; 2], shells: [Contour; 2], holes: [&[Contour]; 2],
        cancel: CancellationToken<'_>,
    ) -> Result<()> {
        self.end_run()?;
        let axis = shells[0].axis;
        while lo < end {
            observe(cancel)?;
            let mut hi = end;
            let sides = core::array::from_fn(|input| {
                let (side, next) = source_piece(&shells[input], lo);
                hi = hi.min(next);
                // 按孔的左端独立定位当前覆盖或下一次进入，不复用候选的孔游标推进。
                let upper = holes[input].partition_point(|hole| hole.range[0] <= lo);
                let active = upper.checked_sub(1).and_then(|i| holes[input].get(i))
                    .filter(|hole| lo < hole.range[1]);
                let floor = if let Some(hole) = active {
                    hi = hi.min(hole.range[1]);
                    Some(hole.left)
                } else {
                    if let Some(next) = holes[input].get(upper) { hi = hi.min(next.range[0]); }
                    None
                };
                [Some(side), floor]
            });
            require(lo < hi)?;
            let mut cuts = [lo; 10];
            cuts[1] = hi;
            let mut count = 2;
            for a in sides[0].into_iter().flatten() {
                for b in sides[1].into_iter().flatten() {
                    for x in a.top.roots(b.top, axis, [lo, hi]).ok_or_else(rejected)?.into_iter().flatten() {
                        cuts[count] = x;
                        count += 1;
                    }
                }
            }
            cuts[..count].sort_unstable();
            for values in cuts[..count].windows(2) {
                observe(cancel)?;
                if values[0] < values[1] {
                    self.check_interval([values[0], values[1]], axis, sides)?;
                }
            }
            lo = hi;
        }
        Ok(())
    }

    fn check_interval(&mut self, [lo, hi]: [Q; 2], axis: Q, [[a, ah], [b, bh]]: [[Option<ProfileSide>; 2]; 2]) -> Result<()> {
        let height = |s: ProfileSide, x| s.top.height(axis, x).ok_or_else(rejected);
        let mid = average(lo, hi).ok_or_else(rejected)?;
        let shell = [a.ok_or_else(rejected)?, b.ok_or_else(rejected)?];
        let outer = if height(shell[0], mid)? < height(shell[1], mid)? { shell[0] } else { shell[1] };
        for side in shell {
            prove_leq(Some(outer.top), Some(side.top), [lo, hi], axis, false)?;
        }
        let mut inner = None;
        let mut floor = Q::ZERO;
        for side in [ah, bh].into_iter().flatten() {
            let h = height(side, mid)?;
            if h > floor { (inner, floor) = (Some(side), h); }
        }
        for side in [ah, bh].into_iter().flatten() {
            prove_leq(Some(side.top), inner.map(|s| s.top), [lo, hi], axis, false)?;
        }
        if height(outer, mid)? <= floor {
            prove_leq(Some(outer.top), inner.map(|s| s.top), [lo, hi], axis, false)?;
            for lane in 0..4 { self.accept(lane, [lo, hi], axis, None)?; }
            return self.end_run();
        }
        prove_leq(inner.map(|s| s.top), Some(outer.top), [lo, hi], axis, true)?;
        let outside = [
            self.accept(0, [lo, hi], axis, Some(outer.bottom))?.ok_or_else(rejected)?,
            self.accept(1, [lo, hi], axis, Some(outer.top))?.ok_or_else(rejected)?,
        ];
        require(outside.iter().all(|p| p[1] == 0))?;
        let interiors = outside.map(|p| p[0]);
        let hole = match inner {
            Some(side) => {
                let lower = self.accept(2, [lo, hi], axis, Some(side.bottom))?.ok_or_else(rejected)?;
                let upper = self.accept(3, [lo, hi], axis, Some(side.top))?.ok_or_else(rejected)?;
                require([lower[0], upper[0]] == interiors && lower[1] == upper[1])?;
                Some(lower[1])
            }
            None => {
                self.accept(2, [lo, hi], axis, None)?;
                self.accept(3, [lo, hi], axis, None)?;
                None
            }
        };
        self.bind_components([lo, hi], interiors, hole)
    }

    fn accept(&mut self, lane: usize, [lo, hi]: [Q; 2], axis: Q, expected: Option<Curve>) -> Result<Option<[usize; 2]>> {
        let head = self.pieces[lane].first();
        let Some(expected) = expected else {
            require(head.is_none_or(|p| hi <= p.range[0]))?;
            return Ok(None);
        };
        let head = head.ok_or_else(rejected)?;
        require(self.used_to[lane].unwrap_or(head.range[0]) == lo && hi <= head.range[1]
            && head.axis == axis && head.curve == expected)?;
        let result = head.components;
        if hi == head.range[1] {
            self.pieces[lane] = &self.pieces[lane][1..];
            self.used_to[lane] = None;
        } else {
            self.used_to[lane] = Some(hi);
        }
        Ok(Some(result))
    }

    fn bind_components(&mut self, [lo, hi]: [Q; 2], interiors: [usize; 2], hole: Option<usize>) -> Result<()> {
        if self.active.as_ref().is_some_and(|run| run.end != lo) { self.end_run()?; }
        if let Some(mut run) = self.active.take() {
            require(run.interiors == interiors)?;
            match (run.opening, hole) {
                (Some((id, _)), Some(next)) => require(id == next)?,
                (Some((id, started_inside)), None) => {
                    if started_inside { self.mark(id, true)?; } else { require(id == 0)?; }
                    run.opening = None;
                }
                (None, Some(id)) => run.opening = Some((id, true)),
                (None, None) => (),
            }
            run.joined |= hole.is_none();
            run.end = hi;
            self.active = Some(run);
        } else {
            self.active = Some(Material { end: hi, interiors, joined: hole.is_none(), opening: hole.map(|id| (id, false)) });
        }
        Ok(())
    }

    fn mark(&mut self, id: usize, hole: bool) -> Result<()> {
        require(self.data.component(id)?.kind == if hole { Hole } else { Interior })?;
        let seen = self.seen.get_mut(id).ok_or_else(rejected)?;
        require(*seen == 0)?;
        *seen = 1;
        Ok(())
    }

    fn end_run(&mut self) -> Result<()> {
        if let Some(run) = self.active.take() {
            require(run.opening.is_none_or(|(id, _)| id == 0))?;
            let [a, b] = run.interiors;
            require((a == b) == run.joined)?;
            self.mark(a, false)?;
            if a != b { self.mark(b, false)?; }
        }
        Ok(())
    }

    pub fn finish(&mut self, cancel: CancellationToken<'_>) -> Result<()> {
        self.end_run()?;
        require(self.pieces.iter().all(|lane| lane.is_empty()))?;
        for seen in self.seen.iter().skip(1) {
            observe(cancel)?;
            require(*seen == 1)?;
        }
        Ok(())
    }
}

/// 按已由原始方向边独立核过的接缝划分开区间。
fn source_piece(shell: &Contour, x: Q) -> (ProfileSide, Q) {
    if let Some(middle) = shell.middle {
        let [start, end] = shell.joins;
        if x < start { return (shell.left, start); }
        if x < end { return (middle, end); }
    }
    (shell.right, shell.range[1])
}

fn average(lo: Q, hi: Q) -> Option<Q> {
    lo.add(hi.sub(lo)?.div(Q::new(2, 1)?)?)
}

/// 高度差在两圆或两水平线时为一次/常数；混合时唯一可能的内部极值是圆心水平坐标。
/// 两端、唯一驻点及开区间严格号足以证明整个区间。这样可检出漏掉的事件，即使本次分割未列出它。
fn prove_leq(a: Option<Curve>, b: Option<Curve>, [lo, hi]: [Q; 2], axis: Q, strict: bool) -> Result<()> {
    let height = |c: Option<Curve>, x| c.map_or(Some(Q::ZERO), |c| c.height(axis, x)).ok_or_else(rejected);
    for x in [lo, hi] { require(height(a, x)? <= height(b, x)?)?; }
    let ca = a.and_then(center);
    let cb = b.and_then(center);
    if let (Some(x), None) | (None, Some(x)) = (ca, cb) {
        if lo < x && x < hi {
            require(if strict { height(a, x)? < height(b, x)? } else { height(a, x)? <= height(b, x)? })?;
        }
    }
    if strict {
        let x = average(lo, hi).ok_or_else(rejected)?;
        require(height(a, x)? < height(b, x)?)?;
    }
    Ok(())
}

fn center(curve: Curve) -> Option<Q> {
    if let Curve::Circle([h, _, _]) = curve { Some(h) } else { None }
}
