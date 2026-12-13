//! 同一正分母的两个距离只需正分母交叉乘、判号和有条件的平方。

use super::{Measure, Source, arithmetic::{Arithmetic, Radical}, metric::{self, Metric}};
use crate::{ClearanceFootKind, ClearanceSupport};
use core::cmp::Ordering::{self, Equal, Greater, Less};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_numeric::RadicalWorkspace;

// 齐次点与分母平方至多 58 行，两个目标各 39 行，交叉比较另计 60 行。
// 按外根权 max(1,√‖Δ‖) 估计，‖Lᵢ‖<2^179，‖A‖<2^422、‖B‖<2^710。
// 交叉常数 <2^486，根内式 <2^836；两次平方后的比较式 <2^1950。
// 再消外根和底根，双操作数预检 15602 位，512 字足够。
const ROWS: usize = 208;
const WIDTH: usize = 512;

/// 同一位置比较两个支撑距离所需的最大独占字区。
pub fn distance_words() -> Result<usize> { RadicalWorkspace::words(ROWS, 1, WIDTH) }

/// @brief 比较左目标的真实最短距离与右目标距离或指定单位的阈值，两个量非负。
/// @pre 两组分类对应同一真点及各自已校验原支撑。字区由本次调用独占。
/// @post 精确等号含相依根。取消、输入或容量错误不交付大小关系。
/// @complexity 固定次数的局部代数运算，比较之间只复用字区，不复用行号。
pub fn compare_distance(
    source: Source, left: (ClearanceSupport, ClearanceFootKind), right: Measure,
    words: &mut [u32], cancel: CancellationToken<'_>,
) -> Result<Ordering> {
    if cancel.is_cancelled() { return Err(Error::new(ErrorCode::Cancelled)); }
    if beyond_limit(right) { return Ok(Less); }
    source.evaluate(words, ROWS, WIDTH, cancel, |w, mask| {
        let p = source.offset([0,0], w, mask, cancel)?;
        let mut domain = Radical { w, delta: p.delta, cancel };
        evaluate(&mut domain, p.l, p.d, left, right)
    })
}

// 源点模长≤(√2+√8)×10⁹，每个支撑至少含一个模长≤√2×10⁹ 的输入点。
pub(super) fn beyond_limit(right: Measure) -> bool {
    match right {
        Measure::Threshold(n) => n >= 6_000_000_000,
        Measure::HalfNanometers(h) => h >= 12_000_000_000,
        Measure::Target(..) => false,
    }
}

/// 共享同一份正分母平方距离公式和有条件消根。所有操作须在同一算术域内完成。
pub(super) fn evaluate<A: Arithmetic>(
    w: &mut A, xy: [A::N; 2], d: A::N, left: (ClearanceSupport, ClearanceFootKind), right: Measure,
) -> Result<Ordering> {
    evaluate_pair(w, [xy,xy], d, left, right)
}

pub(super) fn evaluate_pair<A: Arithmetic>(
    w: &mut A, [p,r]: [[A::N; 2]; 2], d: A::N,
    left: (ClearanceSupport, ClearanceFootKind), right: Measure,
) -> Result<Ordering> {
    let dd = w.square(d)?;
    let x = metric::build(w, p, d, dd, Measure::Target(left.0, left.1))?;
    let y = metric::build(w, r, d, dd, right)?;
    compare(w, x, y)
}

/// @brief 比较两个有理位置到各自已验最近特征的距离。仅用于直段投影候选。
/// @pre xy 为同一正分母 d 的齐次坐标，两个支撑与类别各自对应相同下标的位置。
/// @post 优先用受检整数。仅在局部定宽溢出时调用一次 scratch，重新录入原始几何值。
/// @complexity 常数次精确运算。借用调用方独占的 distance_words 字区，不保留行号。
pub fn compare_projections<'a>(
    xy: [[i128; 2]; 2], d: i128, [left,r]: [(ClearanceSupport, ClearanceFootKind); 2],
    scratch: impl FnOnce() -> Result<&'a mut [u32]>, cancel: CancellationToken<'_>,
) -> Result<Ordering> {
    use super::{arithmetic::Checked, value::Value};
    use crate::segment_profile::{Square, row};
    if cancel.is_cancelled() { return Err(Error::new(ErrorCode::Cancelled)); }
    if !(1..=8_000_000_000_000_000_000).contains(&d)
        || xy.iter().flatten().any(|&v| v.unsigned_abs() > d as u128 * 1_000_000_000)
    {
        return Err(Error::new(ErrorCode::ContractMismatch));
    }
    let right = Measure::Target(r.0,r.1);
    match evaluate_pair(&mut Checked, xy, d, left, right) {
        Err(e) if e.code == ErrorCode::RepresentationCapacityExceeded => {}
        result => return result,
    }
    // 共用零行、四坐标、正分母、分母平方和两个度量，连比较至多 6+6+2×39+60=150 行。
    // |X| ≤ 10⁹d，沿用上述行宽界。没有底根，外根权恒为零。
    let mut w = RadicalWorkspace::new(scratch()?, ROWS, &[], WIDTH, cancel)?;
    let zero = w.integer(0)?;
    let mut lift = |v| -> Result<_> {
        Ok(Value { a: row(&mut w, Square::integer(v), 0, cancel)?, b: zero })
    };
    let [[x,y],[u,v]] = xy;
    let pair = [[lift(x)?,lift(y)?],[lift(u)?,lift(v)?]];
    let d = lift(d)?;
    let mut domain = Radical { w: &mut w, delta: zero, cancel };
    evaluate_pair(&mut domain, pair, d, left, right)
}

// 交叉乘后比较 C+√V−√U。C<0 则交换根项、反转结果，C² 保持不变。
// 仅当 |C|>0 时乘以严格正的 |C|+√V+√U，得到 K+2|C|√V。
fn compare<A: Arithmetic>(w: &mut A, x: Metric<A::N>, y: Metric<A::N>) -> Result<Ordering> {
    let first = w.scale(x.a, y.q)?;
    let second = w.scale(y.a, x.q)?;
    let c = w.sub(first, second)?;
    let sign = w.sign(c)?;
    if x.b.is_none() && y.b.is_none() { return Ok(sign); }
    let zero = w.zero()?;
    // q 为 1、半纳米平方的分母 4 或已受检的原段长平方，至多 8×10¹⁸，q² 小于 i128::MAX。
    let mut scaled = |value: Option<A::N>, q: i128| match value {
        Some(b) => w.scale(b, q*q),
        None => Ok(zero),
    };
    let u = scaled(x.b, y.q)?;
    let v = scaled(y.b, x.q)?;
    if sign == Equal {
        let difference = w.sub(v, u)?;
        return w.sign(difference);
    }
    let (u,v) = if sign == Less { (v,u) } else { (u,v) };
    let cc = w.square(c)?;
    let sum = w.add(cc, v)?;
    let k = w.sub(sum, u)?;
    let result = match w.sign(k)? {
        Greater => Greater,
        Equal => w.sign(v)?,
        Less => {
            // 仅在 K<0 时比较非负幅值。否则平方差为零也可能严格大于。
            let cv = w.mul(cc, v)?;
            let product = w.scale(cv, 4)?;
            let kk = w.square(k)?;
            let difference = w.sub(product, kk)?;
            w.sign(difference)?
        }
    };
    Ok(if sign == Less { result.reverse() } else { result })
}
