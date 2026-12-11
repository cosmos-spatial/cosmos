use cosmos_foundation::Result;
use cosmos_region_boundary::inset::{Coordinate, Cut, Exact, Line, Projection};
use core::cmp::Ordering::{self, Equal, Less, Greater};
use crate::error::{rejected, require};

mod envelope;
use envelope::verify_envelope;

pub(super) struct Certificate<'a> {
    pub(super) source: &'a [Line],
    pub(super) lower: &'a [Line],
    pub(super) upper: &'a [Line],
    pub(super) strip: [Line; 2],
    pub(super) r: u32,
}

#[derive(Clone, Copy)]
pub(super) struct Bound {
    pub(super) x: Coordinate,
    pub(super) cut: Cut,
    pub(super) gap: Ordering,
    pub(super) l: Line,
    pub(super) u: Line,
}

impl Certificate<'_> {
    /// @brief 从真实源检查包络覆盖，再由凹宽的端值与单侧斜率核验完整投影。
    /// @complexity N 条源线、M 个包络支，O(N log(M+1)) 次比较和 O(1) 检查暂存。
    pub(super) fn verify(
        &self, claimed: Projection, exact: &mut Exact<'_, '_>,
    ) -> Result<Option<(Bound, Bound, bool)>> {
        verify_envelope(self.source, self.lower, false, self.r, exact)?;
        verify_envelope(self.source, self.upper, true, self.r, exact)?;
        let [left, right] = self.strip.map(Cut::Vertical);
        let xl = left.x(self.r)?;
        let xr = right.x(self.r)?;
        match claimed {
            Projection::Empty { maximum: None } => {
                require(exact.compare(xl, xr)? == Greater)?;
                Ok(None)
            },
            Projection::Empty { maximum: Some(peak) } => {
                let peak = self.bound(peak, exact)?;
                require(peak.gap == Less)?;
                let l = exact.compare(peak.x, xl)?;
                let r = exact.compare(peak.x, xr)?;
                require(l != Less && r != Greater)?;
                if l != Equal { require(self.slope(peak.x, false, exact)? != Less)?; }
                if r != Equal { require(self.slope(peak.x, true, exact)? != Greater)?; }
                Ok(None)
            },
            Projection::Closed { start, end, area } => {
                let start = self.bound(start, exact)?;
                let end = self.bound(end, exact)?;
                require(start.gap != Less && end.gap != Less)?;
                let extent = exact.compare(start.x, end.x)?;
                let l = exact.compare(start.x, xl)?;
                let r = exact.compare(end.x, xr)?;
                require(l != Less && r != Greater && extent != Greater)?;
                if l != Equal {
                    require(start.gap == Equal && self.slope(start.x, false, exact)? == Greater)?;
                }
                if r != Equal {
                    require(end.gap == Equal && self.slope(end.x, true, exact)? == Less)?;
                }
                let positive = extent == Less &&
                    (start.gap == Greater || end.gap == Greater || self.positive_knot(start, end, exact)?);
                require(positive == area)?;
                Ok(Some((start, end, area)))
            },
        }
    }

    fn positive_knot(&self, start: Bound, end: Bound, exact: &mut Exact<'_, '_>) -> Result<bool> {
        // 在端点之间，W 在每个真实包络细胞仿射。所有折点和两端都为零时，
        // 整段宽为零。检查二分定位对侧，并不依赖生产扫描选用哪个并列折点。
        for lines in [self.lower, self.upper] {
            for pair in lines.windows(2) {
                exact.observe()?;
                let cut = Cut::Crossing(pair[0], pair[1]);
                let x = cut.x(self.r)?;
                if exact.compare(x, start.x)? == Greater && exact.compare(x, end.x)? == Less
                    && self.bound(cut, exact)?.gap == Greater
                {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    fn slope(&self, x: Coordinate, right: bool, exact: &mut Exact<'_, '_>) -> Result<Ordering> {
        let l = self.lower[index_at(self.lower, x, right, self.r, exact)?];
        let u = self.upper[index_at(self.upper, x, right, self.r, exact)?];
        Ok(u.slope_order(l))
    }

    fn bound(&self, cut: Cut, exact: &mut Exact<'_, '_>) -> Result<Bound> {
        match cut {
            Cut::Vertical(line) => require(self.strip.contains(&line))?,
            Cut::Crossing(a, b) => {
                require(self.source.get(a.source()) == Some(&a) && self.source.get(b.source()) == Some(&b))?;
            },
        }
        let x = cut.x(self.r)?;
        let l = self.lower[index_at(self.lower, x, true, self.r, exact)?];
        let u = self.upper[index_at(self.upper, x, true, self.r, exact)?];
        if let Cut::Crossing(a, _) = cut {
            let owner = if a.side() > 0 { l } else { u };
            require(a.side() != 0 && owner.at_point(cut.point(l, self.r)?, self.r, exact)? == Equal)?;
        }
        let gap = cut.gap(l, u, self.r, exact)?;
        Ok(Bound { x, cut, gap, l, u })
    }

    /// 独立读取最终冻结词。用端点邻接的精确折点索引校验每段开边和两个竖侧。
    pub(super) fn verify_words(
        &self, words: &[u64], start: Bound, end: Bound, exact: &mut Exact<'_, '_>,
    ) -> Result<()> {
        let lo0 = index_at(self.lower, start.x, true, self.r, exact)?;
        let lo1 = index_at(self.lower, end.x, false, self.r, exact)?;
        let hi0 = index_at(self.upper, start.x, true, self.r, exact)?;
        let hi1 = index_at(self.upper, end.x, false, self.r, exact)?;
        let mut index = 0;
        let mut check = |line: Line, exact: &Exact<'_, '_>| -> Result<()> {
            exact.observe()?;
            let actual = super::load_line(words, index).ok_or_else(rejected)?;
            index += 1;
            require(actual.parts() == line.parts())
        };
        for &line in self.lower.get(lo0..=lo1).ok_or_else(rejected)? { check(line, exact)?; }
        if end.gap == Greater {
            let Cut::Vertical(line) = end.cut else { return Err(rejected()); };
            self.check_vertical(line, exact)?;
            check(line, exact)?;
        }
        for &line in self.upper.get(hi0..=hi1).ok_or_else(rejected)?.iter().rev() { check(line, exact)?; }
        if start.gap == Greater {
            let Cut::Vertical(line) = start.cut else { return Err(rejected()); };
            self.check_vertical(line, exact)?;
            check(line, exact)?;
        }
        require(index * 3 == words.len())
    }

    fn check_vertical(&self, line: Line, exact: &Exact<'_, '_>) -> Result<()> {
        for &source in self.source {
            exact.observe()?;
            if source.parts() == line.parts() { return Ok(()); }
        }
        Err(rejected())
    }
}

fn index_at(lines: &[Line], x: Coordinate, right: bool, r: u32, exact: &mut Exact<'_, '_>) -> Result<usize> {
    let (mut from, mut to) = (0, lines.len() - 1);
    while from < to {
        let mid = from + (to - from) / 2;
        let point = Cut::Crossing(lines[mid], lines[mid + 1]).x(r)?;
        let order = exact.compare(point, x)?;
        if order == Less || (order == Equal && right) {
            from = mid + 1;
        } else {
            to = mid;
        }
    }
    Ok(from)
}
