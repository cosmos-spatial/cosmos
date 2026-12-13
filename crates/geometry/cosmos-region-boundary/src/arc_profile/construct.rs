use crate::ClearanceSupport;
use cosmos_pointset::Point;
use super::{Candidate, Chart, CircularSource, Exact, Form, OCCURRENCES, Query, Root};
use core::cmp::Ordering::{Equal, Less};
use cosmos_foundation::{Error, ErrorCode, Result};
use cosmos_intersection::ArcDirection;
use cosmos_support_checker::DirectedFragment;

type V = [i128; 2];

/// @brief 生成第 index 图上两端、投影或弧向、上下界的全部实根出现。
/// @pre 路径为已校验的有向弧或整圆一周。图号从 0 起，至多 3。
/// @post 分母 1+t² 恒正。包含域外根和每个重根的两次出现，常等式没有孤立根。
/// @complexity 每图至多 14 次出现、91 次插入比较。独占数值区，失败不交付部分候选。
pub fn build_chart(query: Query, index: u8, work: &mut Exact<'_, '_>) -> Result<Candidate> {
    let chart = source_chart(query.source(), index)?;
    let o = match query.source() {
        CircularSource::Arc(DirectedFragment::Arc { center, .. }) => center.map(i128::from),
        CircularSource::Traversal(path) => xy(path.center),
        _ => return Err(invalid()),
    };
    let (forms, union) = constraints(query, o, chart.u, chart.w);
    let mut candidate = Candidate { chart, forms, union, order: [0; OCCURRENCES], len: 0 };
    sort(&mut candidate, work)?;
    Ok(candidate)
}

/// 生成指定行程图的方向与精确尾参数。空目标时也能取得真实行程边界。
/// 最多四步旋转，输入非法或图号越界时拒绝。
pub fn source_chart(source: CircularSource, index: u8) -> Result<Chart> {
    source.validate()?;
    let (mut u, end, direction) = match source {
        CircularSource::Arc(DirectedFragment::Arc { start, end, center, direction }) => {
            let o = center.map(i128::from);
            (diff(start.map(i128::from), o), Some(diff(end.map(i128::from), o)), direction)
        }
        CircularSource::Traversal(path) => (diff(xy(path.start), xy(path.center)), None, path.direction),
        _ => return Err(invalid()),
    };
    for i in 0..4 {
        let w = match direction {
            ArcDirection::Counterclockwise => [-u[1], u[0]],
            ArcDirection::Clockwise => [u[1], -u[0]],
        };
        // 整周无须寻找尾图，四张图均为完整四分之一圆。每张图端均编码成 1/1。
        let Some(e) = end else {
            if index == i {
                return Ok(Chart { u, w, limit: Root::ratio(1, 1), last: i == 3 });
            }
            u = w;
            continue;
        };
        let (x, y) = (dot(e, u), dot(e, w));
        let last = x >= 0 && y > 0;
        if i == index {
            // 未约分分母可达 16×10¹⁸。两个分量皆正且在 u64 内。
            let limit = if last {
                Root::ratio(y as u64, (dot(u, u) + x) as u64)
            } else {
                Root::ratio(1, 1)
            };
            return Ok(Chart { u, w, limit, last });
        }
        if last { break; }
        u = w;
    }
    Err(invalid())
}

// w 为沿行程旋转四分之一周的径向量。线性项 G+H cosθ+b sinθ
// 乘以 1+t² 后变为 (G−H)t²+2bt+(G+H)，底根常数同加到两端。
fn constraints(query: Query, o: V, u: V, w: V) -> ([Form; 6], bool) {
    let s = i128::from(query.threshold());
    let fragment = match query.target() {
        ClearanceSupport::Point(p) => return radial_only(o, u, w, xy(p), 0, s),
        ClearanceSupport::Circle { center, through } => {
            let v = diff(xy(through), xy(center));
            return radial_only(o, u, w, xy(center), dot(v, v), s);
        }
        ClearanceSupport::Fragment(f) => f,
    };
    let (start, end, origin) = match fragment {
        DirectedFragment::Segment { start, end } => (start, end, end),
        DirectedFragment::Arc { start, end, center, .. } => (start, end, center),
    };
    let [p, q, z] = [start, end, origin].map(|v| v.map(i128::from));
    let r = dot(diff(p, z), diff(p, z));
    let form = |g, k, b, h| Form { a: g - k, b, c: g + k, h, r };
    let disk = |center, radius, h| disk_form(diff(o, center), u, w, radius, h, r);
    let a = disk(p, s * s, 0);
    let b = disk(q, s * s, 0);
    match fragment {
        DirectedFragment::Segment { .. } => {
            let (v, d) = (diff(q, p), diff(o, p));
            let early = form(dot(v, d), dot(v, u), dot(v, w), 0);
            let late = form(dot(v, diff(q, o)), -dot(v, u), -dot(v, w), 0);
            let top = form(det(v, d), det(v, u), det(v, w), -s);
            ([a, b, early, late, top, Form { h: s, ..top }], false)
        }
        DirectedFragment::Arc { direction, .. } => {
            let [f, g, d] = [p, q, o].map(|v| diff(v, z));
            let sign = match direction {
                ArcDirection::Counterclockwise => 1,
                ArcDirection::Clockwise => -1,
            };
            let side = |v, k| form(k * det(v, d), k * det(v, u), k * det(v, w), 0);
            let outer = disk(z, r + s * s, -2 * s);
            // s>R 时下限已为负。仅 s=R 仍需保留圆心处的等号。
            let inner = if s * s > r { form(1, 0, 0, 0) } else { Form { h: 2 * s, ..outer } };
            ([a, b, side(f, sign), side(g, -sign), outer, inner], sign * det(f, g) < 0)
        }
    }
}

fn xy(p: Point) -> V { [i128::from(p.x()), i128::from(p.y())] }

fn disk_form(d: V, u: V, w: V, radius_squared: i128, h: i128, r: i128) -> Form {
    let g = dot(d, d) + dot(u, u) - radius_squared;
    let k = 2 * dot(d, u);
    Form { a: g - k, b: 2 * dot(d, w), c: g + k, h, r }
}

// r=0 仅来自单点。此时无内界和底根项，根基占位为 1。
// 整圆无方向门限，无论源位置是否在窗口内，均只取径向的真实内外界。
fn radial_only(o: V, u: V, w: V, center: V, r: i128, s: i128) -> ([Form; 6], bool) {
    let base = r.max(1);
    let mut forms = [Form { a: 1, b: 0, c: 1, h: 0, r: base }; 6];
    let h = if r == 0 { 0 } else { -2 * s };
    forms[4] = disk_form(diff(o, center), u, w, r + s * s, h, base);
    if r > 0 && s * s <= r { forms[5] = Form { h: 2 * s, ..forms[4] }; }
    (forms, false)
}

fn sort(c: &mut Candidate, work: &mut Exact<'_, '_>) -> Result<()> {
    let mut values = [Root::ratio(0, 1); OCCURRENCES];
    let mut insert = |work: &mut Exact<'_, '_>, id, value| -> Result<()> {
        let mut pos = c.len;
        if pos == OCCURRENCES { return Err(invalid()); }
        while pos > 0 && work.compare(value, values[pos - 1])? == Less {
            values[pos] = values[pos - 1];
            c.order[pos] = c.order[pos - 1];
            pos -= 1;
        }
        c.order[pos] = id;
        values[pos] = value;
        c.len += 1;
        Ok(())
    };
    insert(work, 0, Root::ratio(0, 1))?;
    insert(work, 1, c.chart.limit)?;
    for (i, &form) in c.forms.iter().enumerate() {
        let id = 2 + 2 * i as u8;
        let signs = work.signs(form)?;
        if signs.lead == Equal {
            if form.b != 0 { insert(work, id, Root { form, branch: 0 })?; }
        } else if signs.discriminant != Less {
            insert(work, id, Root { form, branch: -1 })?;
            insert(work, id + 1, Root { form, branch: 1 })?;
        }
    }
    Ok(())
}

fn diff(a: V, b: V) -> V { [a[0] - b[0], a[1] - b[1]] }
fn dot(a: V, b: V) -> i128 { a[0] * b[0] + a[1] * b[1] }
fn det(a: V, b: V) -> i128 { a[0] * b[1] - a[1] * b[0] }
fn invalid() -> Error { Error::new(ErrorCode::ContractMismatch) }
