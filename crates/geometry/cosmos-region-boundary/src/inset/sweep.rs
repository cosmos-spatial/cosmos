use super::{Coordinate, Cut, Exact, Line, Projection, line::invariant};
use cosmos_foundation::Result;
use core::cmp::Ordering::{Equal, Greater, Less};

/// @brief 在线性合并的包络细胞内精确裁切 y 上下界并保持闭端点。
/// @pre lower/upper 为已排序包络，strip 是原材料的两个竖投影界向内平移。
/// @post 可行横投影完整。空候选携带最大宽度位置或相反竖界；退化保留等号。
/// @complexity 两侧合计 m 个断点，O(m) 次精确比较，无额外区间数组。
pub fn project(
    lo: &[Line], hi: &[Line], strip: [Line; 2], r: u32, exact: &mut Exact<'_, '_>,
) -> Result<Projection> {
    let [first, last] = strip.map(Cut::Vertical);
    let boundary = exact.compare(first.x(r)?, last.x(r)?)?;
    if boundary == Greater { return Ok(Projection::Empty { maximum: None }); }
    let mut lower = Chain::new(lo)?;
    let mut upper = Chain::new(hi)?;
    let mut here = first;
    let mut leading = None;
    let mut trailing = None;
    let mut area = false;
    let mut maximum = first;
    let mut previous_slope = None;
    let mut peak_found = false;
    loop {
        exact.observe()?;
        let x = here.x(r)?;
        lower.advance(x, r, exact)?;
        upper.advance(x, r, exact)?;
        let l = lower.line();
        let u = upper.line();
        let sign = here.gap(l, u, r, exact)?;
        if exact.compare(x, last.x(r)?)? == Equal {
            if sign != Less {
                if leading.is_none() { leading = Some(here); }
                trailing = Some(here);
            }
            if !peak_found { maximum = here; }
            break;
        }
        let slope = u.slope_order(l);
        if !peak_found && slope != Greater {
            // 宽度为凹折线，第一次不增的细胞左端即是有限最大值位置。
            maximum = here;
            peak_found = true;
        }
        if let Some(previous) = previous_slope
            && previous < slope
        {
            return Err(invariant());
        }
        previous_slope = Some(slope);
        let mut next = last;
        for knot in [lower.next(), upper.next()].into_iter().flatten() {
            if exact.compare(knot.x(r)?, next.x(r)?)? == Less { next = knot; }
        }
        let next_sign = next.gap(l, u, r, exact)?;
        if sign != Less || next_sign != Less {
            let begin = if sign == Less { Cut::Crossing(l, u) } else { here };
            let end = if next_sign == Less { Cut::Crossing(l, u) } else { next };
            if leading.is_none() { leading = Some(begin); }
            trailing = Some(end);
            area |= sign == Greater || next_sign == Greater;
        }
        here = next;
    }
    match (leading, trailing) {
        (Some(start), Some(end)) => Ok(Projection::Closed { start, end, area }),
        (None, None) => Ok(Projection::Empty { maximum: Some(maximum) }),
        _ => Err(invariant()),
    }
}

struct Chain<'a> { lines: &'a [Line], index: usize }

impl<'a> Chain<'a> {
    fn new(lines: &'a [Line]) -> Result<Self> {
        if lines.is_empty() { return Err(invariant()); }
        Ok(Self { lines, index: 0 })
    }

    fn line(&self) -> Line { self.lines[self.index] }

    fn next(&self) -> Option<Cut> {
        self.lines.get(self.index + 1).map(|&line| Cut::Crossing(self.line(), line))
    }

    fn advance(&mut self, x: Coordinate, r: u32, exact: &mut Exact<'_, '_>) -> Result<()> {
        while let Some(next) = self.next() {
            if exact.compare(next.x(r)?, x)? == Greater { break; }
            self.index += 1;
        }
        Ok(())
    }
}

/// @brief 枚举有效横投影内具有开长度的下支、右竖边、反向上支和左竖边。
/// @complexity m 个包络支用 O(m) 次精确比较。边的数组由调用方按最终数量取得。
pub fn visit_active(
    lower: &[Line], upper: &[Line], start: Cut, end: Cut, r: u32, exact: &mut Exact<'_, '_>,
    mut visit: impl FnMut(Line) -> Result<()>,
) -> Result<()> {
    let lo = active_range(lower, start.x(r)?, end.x(r)?, r, exact)?;
    let hi = active_range(upper, start.x(r)?, end.x(r)?, r, exact)?;
    for &line in lo { exact.observe()?; visit(line)?; }
    if let Cut::Vertical(line) = end
        && end.gap(lo[lo.len() - 1], hi[hi.len() - 1], r, exact)? == Greater
    {
        visit(line)?;
    }
    for &line in hi.iter().rev() { exact.observe()?; visit(line)?; }
    if let Cut::Vertical(line) = start
        && start.gap(lo[0], hi[0], r, exact)? == Greater
    {
        visit(line)?;
    }
    Ok(())
}

fn active_range<'a>(
    lines: &'a [Line], start: Coordinate, end: Coordinate, r: u32, exact: &mut Exact<'_, '_>,
) -> Result<&'a [Line]> {
    let mut first = 0;
    let mut last = lines.len();
    for (i, pair) in lines.windows(2).enumerate() {
        let x = Cut::Crossing(pair[0], pair[1]).x(r)?;
        if exact.compare(x, start)? != Greater { first = i + 1; }
        if exact.compare(x, end)? != Less { last = i + 1; break; }
    }
    lines.get(first..last).filter(|lines| !lines.is_empty()).ok_or_else(invariant)
}
