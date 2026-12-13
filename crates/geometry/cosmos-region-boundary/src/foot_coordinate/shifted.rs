//! 正净距、异宽时比较同一点到两个支撑的距离差与半纳米偏移。
//! 源盘半径已抵消。每次平方都先确定两侧符号，等号不要求各根独立。

use super::{Measure, Source, arithmetic::{Arithmetic, Checked, Radical}, metric, native};
use crate::{ClearanceFootKind, ClearanceSupport};
use core::cmp::Ordering::{self, Equal, Greater, Less};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_numeric::RadicalWorkspace;

type Feature = (ClearanceSupport, ClearanceFootKind);

// 原坐标及两度量 136 行。缩放至多 28 行，L 判号 60 行，P、Q 与最终判号至多 170 行。
// 最终单根消去后带根绝对权和小于 2^3929，消行程外根和底根后双操作数预检不超过 31440 位。
const ROWS: usize = 400;
const WIDTH: usize = 1024;

/// 一次异宽正距离比较所用的最大独占字区。普通距离可顺序复用其前缀。
pub fn shifted_words() -> Result<usize> { RadicalWorkspace::words(ROWS, 1, WIDTH) }

/// @brief 比较 D₁ 与 D₂+diff/2，diff 是左宽减右宽的正整数纳米差。
/// @pre 同一真点和已校验的原支撑与足点类别。调用方独占 shifted_words 大小的暂存。
/// @post 精确保留等号。只对显式有理形态未覆盖或受检整数溢出按原输入重算。
/// @complexity 固定次代数运算。暂存仅在定宽未决时借一次，不跨调用保留行号。
pub fn compare_shifted<'a>(
    source: Source, left: Feature, right: Feature, diff: u32,
    scratch: impl FnOnce() -> Result<&'a mut [u32]>, cancel: CancellationToken<'_>,
) -> Result<Ordering> {
    if cancel.is_cancelled() { return Err(Error::new(ErrorCode::Cancelled)); }
    if diff == 0 { return Err(Error::new(ErrorCode::ContractMismatch)); }
    if let Some((xy, d)) = native::coordinates(source) {
        match evaluate(&mut Checked, xy, d, left, right, diff) {
            Err(e) if e.code == ErrorCode::RepresentationCapacityExceeded => {}
            other => return other,
        }
    }
    source.evaluate(scratch()?, ROWS, WIDTH, cancel, |w, mask| {
        let p = source.offset([0, 0], w, mask, cancel)?;
        let mut domain = Radical { w, delta: p.delta, cancel };
        evaluate(&mut domain, p.l, p.d, left, right, diff)
    })
}

/// 用共同的 T=q₁q₂d² 消分母。4TD₁²=A−√U，4TD₂²=B−√V，H=T·diff²。
fn evaluate<W: Arithmetic>(
    w: &mut W, xy: [W::N; 2], d: W::N, left: Feature, right: Feature, diff: u32,
) -> Result<Ordering> {
    let dd = w.square(d)?;
    let x = metric::build(w, xy, d, dd, Measure::Target(left.0, left.1))?;
    let y = metric::build(w, xy, d, dd, Measure::Target(right.0, right.1))?;
    // q ≤ 8×10¹⁸，q² 和 q₁q₂ 均适合 i128。16q² 不能先用定宽标量合成。
    let a = w.scale(x.a, 4 * y.q)?;
    let b = w.scale(y.a, 4 * x.q)?;
    let mut scaled = |value: Option<W::N>, q: i128| match value {
        None => w.zero(),
        Some(r) => {
            let t = w.scale(r, q * q)?;
            w.scale(t, 16)
        }
    };
    let u = scaled(x.b, y.q)?;
    let v = scaled(y.b, x.q)?;
    let t = w.scale(dd, x.q * y.q)?;
    let h = w.scale(t, i128::from(diff).pow(2))?;
    let delta = w.sub(a, b)?;
    let c = w.sub(delta, h)?;

    // 比较 L=C−√U+√V 和非负的 2√(H(B−√V))。
    // 无径向外根时直接比较，避免为零系数做不必要的平方。
    if x.b.is_none() && y.b.is_none() {
        if w.sign(c)? == Less { return Ok(Less); }
        let cc = w.square(c)?;
        let hb = w.mul(h, b)?;
        let four_hb = w.scale(hb, 4)?;
        let gap = w.sub(cc, four_hb)?;
        return w.sign(gap);
    }
    let cc = w.square(c)?;
    if w.sign(c)? == Less {
        let gap = w.sub(cc, v)?;
        if w.sign(gap)? == Greater { return Ok(Less); }
    }
    // C+√V 非负，此时 L 与 (C+√V)²−U 同号，含双方均为零的情形。
    let sum = w.add(cc, v)?;
    let k = w.sub(sum, u)?;
    let twice = w.scale(c, 2)?;
    if linear(w, k, twice, v)? == Less { return Ok(Less); }

    // L²−4H(B−√V) = P+Q√V。P=M−2C√U，Q=E−2√U。
    let base = w.add(sum, u)?;
    let hb = w.mul(h, b)?;
    let four_hb = w.scale(hb, 4)?;
    let m = w.sub(base, four_hb)?;
    let minus = w.scale(c, -2)?;
    let p = linear(w, m, minus, u)?;
    if w.sign(v)? == Equal { return Ok(p); }
    let four_h = w.scale(h, 4)?;
    let e = w.add(twice, four_h)?;
    let four_u = w.scale(u, 4)?;
    let ee = w.square(e)?;
    let q = match w.sign(e)? {
        Less => Less,
        Equal => w.sign(four_u)?.reverse(),
        Greater => {
            let gap = w.sub(ee, four_u)?;
            w.sign(gap)?
        }
    };
    if q == Equal || p == q { return Ok(p); }
    if p == Equal { return Ok(q); }

    // 只有 P 与 Q√V 严格异号才取平方差，最后按 P 的符号定向。
    let mm = w.square(m)?;
    let product = w.mul(cc, four_u)?;
    let lhs = w.add(mm, product)?;
    let factor = w.add(ee, four_u)?;
    let rhs = w.mul(factor, v)?;
    let z = w.sub(lhs, rhs)?;
    let ev = w.mul(e, v)?;
    let cm = w.mul(c, m)?;
    let weight = w.sub(ev, cm)?;
    let t = w.scale(weight, 4)?;
    let sign = linear(w, z, t, u)?;
    Ok(if p == Less { sign.reverse() } else { sign })
}

/// z+t√u 的符号，u 由度量保证非负。最坏为四次判号、两次平方、一次乘和一次减。
fn linear<W: Arithmetic>(w: &mut W, z: W::N, t: W::N, u: W::N) -> Result<Ordering> {
    let first = w.sign(z)?;
    if w.sign(u)? == Equal { return Ok(first); }
    let last = w.sign(t)?;
    if last == Equal || first == last { return Ok(first); }
    if first == Equal { return Ok(last); }
    let zz = w.square(z)?;
    let tt = w.square(t)?;
    let ttu = w.mul(tt, u)?;
    let diff = w.sub(zz, ttu)?;
    let sign = w.sign(diff)?;
    Ok(if first == Less { sign.reverse() } else { sign })
}
