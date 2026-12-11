//! 从实际发布输入重借见证片段，独立验算坐标关联和实点差向量。
use super::{DistanceSource, Geometry, Numbers, Pair, Point, Search, Value, candidates::contains};
use crate::{algebraic::general::{geometry::{Carrier, SourceEdge}, numbers::ValueRef},
    error::{rejected, require}};
use cosmos_foundation::Result;
use cosmos_intersection::RationalInputLimbs;
use cosmos_intersection::algebraic_pair::{AlgebraicCoordinateFormula as Formula, algebraic_coordinate_cmp};
use cosmos_numeric::{IntegerSign, RadicalExpression, RadicalWorkspace};
use core::cmp::Ordering::{Equal, Greater, Less};

/// @brief 在采用新的上界剪枝前，用精确数值独立确认平方距不超过该二进定点上界。
/// @pre 比较对象为同一个已绑定的目标记录。上界的公共分母为 2^48。
pub(super) fn allows_upper(search: &mut Search<'_, '_>, upper: u128) -> Result<bool> {
    let eval = &mut search.scratch.eval;
    let mut proposed = Numbers::new(eval.ledger)?;
    let shift = upper.trailing_zeros().min(48);
    let numerator = upper >> shift;
    let denominator = 1u64 << (48 - shift);
    let n: [u32; 4] = core::array::from_fn(|i| (numerator >> (i * 32)) as u32);
    let d = [denominator as u32, (denominator >> 32) as u32];
    let n = &n[..n.iter().rposition(|&word| word != 0).map_or(0, |i| i + 1)];
    let d = &d[..if d[1] == 0 { 1 } else { 2 }];
    let sign = if n.is_empty() { IntegerSign::Zero } else { IntegerSign::Positive };
    let limit = proposed.append_rational(RationalInputLimbs { sign, numerator: n, denominator: d }, eval.cancel)?;
    let squared = search.pair.ok_or_else(rejected)?.squared;
    Ok(eval.compare_views(search.best.get(squared)?, proposed.get(limit)?)? != Greater)
}

/// @brief 核验冻结候选的距离及两点在原输入上的归属。正距时实际差向量按轴展开后重新比较。
/// @note 零距只要求两轴相等且都在各自支撑内。正距候选至多有一个共同活跃外根。
/// @complexity 固定次数验算。每次使用的底根数随实际获选点和片段，最多四根。
pub(super) fn check(sources: [DistanceSource<'_>; 2], search: &mut Search<'_, '_>) -> Result<()> {
    search.reset()?;
    let g = &mut search.scratch;
    let Pair { squared, points: [[x, y], [u, v]] } = search.pair.ok_or_else(rejected)?;
    let mut copy = |value| g.numbers.copy(&search.best, value, g.eval.cancel);
    let [squared, x, y, u, v] = [copy(squared)?, copy(x)?, copy(y)?, copy(u)?, copy(v)?];
    match g.sign(squared)? {
        Less => return Err(rejected()),
        Equal => require(g.cmp_point([x, y], [u, v])? == Equal)?,
        _ => squared_equal(g, [[x, y], [u, v]], squared)?,
    }
    for ((source, id), point) in sources.into_iter().zip(search.witness).zip([[x, y], [u, v]]) {
        if source.is_point() {
            let input = source.point_in(g)?;
            require(g.cmp_point(input, point)? == Equal)?;
        } else {
            let edge = SourceEdge::from_raw(source.edge(id, g.eval.cancel)?, &mut g.numbers, &mut g.eval)?;
            match edge.carrier {
                Carrier::Line(abc) => on_line(g, point, abc)?,
                Carrier::Circle { center, rho, .. } => squared_equal(g, [point, center], rho)?,
            }
            require(contains(g, edge, point)?)?;
        }
    }
    Ok(())
}

fn on_line(g: &mut Geometry<'_, '_>, [x, y]: Point, [a, b, c]: [Value; 3]) -> Result<()> {
    let input = get(&g.numbers, [x, y, a, b, c])?;
    g.eval.run(input, 88, |w, _, [x, y, a, b, c]| {
        let zero = w.integer(0)?;
        let root = common_root(w, [x, y], zero)?;
        let ax = scale(w, x, a.numerator.constant)?;
        let by = scale(w, y, b.numerator.constant)?;
        let sum = combine(w, ax, by, root, false)?;
        require(algebraic_coordinate_cmp(w, sum, c)? == Equal)
    })
}

fn squared_equal(g: &mut Geometry<'_, '_>, [[x, y], [u, v]]: [Point; 2], expected: Value) -> Result<()> {
    let input = get(&g.numbers, [x, y, u, v, expected])?;
    g.eval.run(input, 120, |w, _, [x, y, u, v, expected]| {
        let zero = w.integer(0)?;
        let root = common_root(w, [x, y, u, v], zero)?;
        let dx = combine(w, x, u, root, true)?;
        let dy = combine(w, y, v, root, true)?;
        let xx = square(w, dx, root)?;
        let yy = square(w, dy, root)?;
        let actual = combine(w, xx, yy, root, false)?;
        require(algebraic_coordinate_cmp(w, actual, expected)? == Equal)
    })
}

fn get<'a, const N: usize>(numbers: &'a Numbers<'_>, values: [Value; N]) -> Result<[ValueRef<'a>; N]> {
    let initial = numbers.get(values[0])?;
    let mut result = [initial; N];
    for (value, output) in values.into_iter().zip(&mut result) { *output = numbers.get(value)?; }
    Ok(result)
}

/// 每个活跃外根与第一条按真值相等。惰性忽略权重为零的根，避免引入无关域。
fn common_root<const N: usize>(w: &mut RadicalWorkspace<'_, '_, '_>, values: [Formula; N], zero: usize) -> Result<usize> {
    let mut root = None;
    for value in values {
        let term = value.numerator;
        if w.sign(term.weight)? == Equal { continue; }
        if let Some(current) = root {
            let difference = w.sub(current, term.radicand)?;
            require(w.sign(difference)? == Equal)?;
        } else {
            root = Some(term.radicand);
        }
    }
    Ok(root.unwrap_or(zero))
}

fn scale(w: &mut RadicalWorkspace<'_, '_, '_>, mut value: Formula, factor: usize) -> Result<Formula> {
    value.numerator.constant = w.mul(value.numerator.constant, factor)?;
    value.numerator.weight = w.mul(value.numerator.weight, factor)?;
    Ok(value)
}

fn combine(w: &mut RadicalWorkspace<'_, '_, '_>, a: Formula, b: Formula, root: usize, subtract: bool) -> Result<Formula> {
    let (a, b, denominator) = (scale(w, a, b.denominator)?, scale(w, b, a.denominator)?, w.mul(a.denominator, b.denominator)?);
    let (constant, weight) = if subtract {
        (w.sub(a.numerator.constant, b.numerator.constant)?, w.sub(a.numerator.weight, b.numerator.weight)?)
    } else {
        (w.add(a.numerator.constant, b.numerator.constant)?, w.add(a.numerator.weight, b.numerator.weight)?)
    };
    Ok(Formula { numerator: RadicalExpression { constant, weight, radicand: root }, denominator })
}

fn square(w: &mut RadicalWorkspace<'_, '_, '_>, value: Formula, root: usize) -> Result<Formula> {
    let a = value.numerator.constant;
    let b = value.numerator.weight;
    let aa = w.mul(a, a)?;
    let bb = w.mul(b, b)?;
    let base_square = w.mul(bb, root)?;
    let ab = w.mul(a, b)?;
    let constant = w.add(aa, base_square)?;
    let weight = w.add(ab, ab)?;
    let denominator = w.mul(value.denominator, value.denominator)?;
    Ok(Formula { numerator: RadicalExpression { constant, weight, radicand: root }, denominator })
}
