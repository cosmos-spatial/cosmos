//! 闭直段投影与同向径向足点的精确半格谓词。

use super::{Image, Source, homogeneous::Offset, value::Work};
use core::cmp::Ordering::{self, Equal, Greater, Less};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_numeric::RadicalWorkspace;

// 带根绝对权中外根按 max(1,√‖Δ‖) 计。‖T‖<2^71，‖D‖<2^143，‖Lᵢ‖<2^178。
// 径向平方差 <2^430，消两层根后至多 1720 位。双操作数预检 3442 位。
// 偏移最多 52 行。投影再用 20 行；径向判号 4+2×6+2×3+2+4=28 行。
const ROWS: usize = 96;
const WIDTH: usize = 128;

/// 单个比较调用的最大独占字数。两轴和格号检查可顺序重用。
pub fn words() -> Result<usize> { RadicalWorkspace::words(ROWS, 1, WIDTH) }

/// @brief 比较 2F[axis] 与 h 的真实大小。投影保留正分母，径向按符号分支平方。
/// @pre source 来自已核对行程点，image 为已核对的段内或径向足点，坐标单位为纳米。
/// @post 不物化近似值；非法轴、数值容量失败和取消没有次序结论。
/// @complexity 一次展开，固定数量的单底根有序对运算，独占受控字区，无持久引用。
pub fn compare(
    source: Source, image: Image, axis: usize, h: i128, words: &mut [u32], cancel: CancellationToken<'_>,
) -> Result<Ordering> {
    if cancel.is_cancelled() { return Err(Error::new(ErrorCode::Cancelled)); }
    if axis >= 2 { return Err(Error::new(ErrorCode::ContractMismatch)); }
    // 足点在目标支撑上。先排除物理窗外的比较界，再计算差和平方。
    if h >= 8_000_000_000 { return Ok(Less); }
    if h <= -8_000_000_000 { return Ok(Greater); }
    let (a,b) = match image {
        Image::Project { start, end } => (start, end),
        Image::Radial { center, through } => (center, through),
    };
    let o = a.map(i128::from);
    let v = [0,1].map(|i| i128::from(b[i]) - o[i]);
    let q = v[0]*v[0] + v[1]*v[1];
    if q == 0 { return Err(Error::new(ErrorCode::ContractMismatch)); }
    let s = h - 2*o[axis];

    source.evaluate(words, ROWS, WIDTH, cancel, |w, mask| {
        let p = source.offset(o, w, mask, cancel)?;
        match image {
            Image::Project { .. } => {
                let x = p.l[0].scale(w, v[0], cancel)?;
                let y = p.l[1].scale(w, v[1], cancel)?;
                let projection = x.add(w, y)?.scale(w, 2*v[axis], cancel)?;
                let threshold = p.d.scale(w, s*q, cancel)?;
                projection.sub(w, threshold)?.sign(w, p.delta)
            }
            Image::Radial { .. } => radial(w, p, axis, q, s, cancel),
        }
    })
}

// L 非零。比较 2√q Lᵢ/|L| 与 s。异号和零无需平方，负数按绝对值逆序比较。
fn radial(
    w: &mut Work<'_, '_, '_>, p: Offset, i: usize, q: i128, s: i128, cancel: CancellationToken<'_>,
) -> Result<Ordering> {
    let sign = p.l[i].sign(w, p.delta)?;
    let threshold = s.cmp(&0);
    if sign != threshold || sign == Equal { return Ok(sign.cmp(&threshold)); }
    let ss = s*s;
    let x = p.l[i].square(w, p.delta)?.scale(w, 4*q-ss, cancel)?;
    let y = p.l[1-i].square(w, p.delta)?.scale(w, ss, cancel)?;
    let order = x.sub(w, y)?.sign(w, p.delta)?;
    Ok(if sign == Less { order.reverse() } else { order })
}
