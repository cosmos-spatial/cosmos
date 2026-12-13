//! 两个独立的真点到同一参考点的距离序。按原参数分别恢复，不需要二者共用路径或根基。

use super::{Source, homogeneous::Offset, native, value::{Value, Work}};
use crate::{arc_profile, segment_profile::Leaf};
use core::cmp::Ordering;
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_numeric::RadicalExpression;
use cosmos_pointset::Point;

// 恢复与平方各侧 52+20 行，两组交叉差 12 行，双外根判号至多 28 行。
// 交叉式带根权和 < 2^650，至多四层消根。宽度覆盖 20802 位的双操作数预检。
const ROWS: usize = 192;
const WIDTH: usize = 704;

/// 完整比较所需的独占字区。显式有理点的定宽比较成功时无需申请。
pub fn point_order_words() -> Result<usize> { Work::words(ROWS, 2, WIDTH) }

/// @brief 比较两个行程点到同一整纳米参考点的距离，左点更近返回 Less。
/// @pre 两侧均来自已核验的原图和参数，scratch 在本次同步调用中独占，至少为 point_order_words。
/// @post 仅在定宽形态不支持或受检溢出时用原输入重算。等号按实值，取消和资源错误直接退出。
/// @complexity 有限输入域内为常数次代数运算。每次重建至多两个底根的行表，不保留行号。
pub fn compare_point_order<'a>(
    sources: [Source; 2], reference: Point, scratch: impl FnOnce() -> Result<&'a mut [u32]>,
    cancel: CancellationToken<'_>,
) -> Result<Ordering> {
    if cancel.is_cancelled() { return Err(Error::new(ErrorCode::Cancelled)); }
    let o = [i128::from(reference.x()), i128::from(reference.y())];
    if let Some(order) = fixed(sources, o) { return Ok(order); }

    let mut bases = [1; 2];
    let mut masks = [0; 2];
    let mut count = 0;
    for (i, source) in sources.into_iter().enumerate() {
        let Some(root) = source.base() else { continue; };
        if root <= 0 { return Err(Error::new(ErrorCode::ContractMismatch)); }
        if count == 0 || bases[0] != root {
            bases[count] = root;
            count += 1;
        }
        masks[i] = if root == bases[0] { 1 } else { 2 };
    }
    let leaves = bases.map(Leaf::new);
    let refs = [&leaves[0].value(cancel)?, &leaves[1].value(cancel)?];
    let mut w = Work::new(scratch()?, ROWS, &refs[..count], WIDTH, cancel)?;
    let left = sources[0].offset(o, &mut w, masks[0], cancel)?;
    let right = sources[1].offset(o, &mut w, masks[1], cancel)?;
    let (a, b) = squared(&mut w, &left)?;
    let (c, d) = squared(&mut w, &right)?;

    // a/b 与 c/d 均为平方距且分母严格正。按右侧外根拆开 ad−bc，
    // 每个系数仍是左侧外根上的有序对，即使两个根相关也无需除法。
    let mut coefficient = |x, y| -> Result<_> {
        let ax = a.times(&mut w, x)?;
        let by = b.times(&mut w, y)?;
        let v = ax.sub(&mut w, by)?;
        Ok(RadicalExpression { constant: v.a, weight: v.b, radicand: left.delta })
    };
    let f = coefficient(d.a, c.a)?;
    let g = coefficient(d.b, c.b)?;
    arc_profile::sign_nested(&mut w, f, g, right.delta)
}

fn squared(w: &mut Work<'_, '_, '_>, p: &Offset) -> Result<(Value, Value)> {
    let x = p.l[0].square(w, p.delta)?;
    let y = p.l[1].square(w, p.delta)?;
    Ok((x.add(w, y)?, p.d.square(w, p.delta)?))
}

fn fixed([left, right]: [Source; 2], o: [i128; 2]) -> Option<Ordering> {
    let ratio = |source| {
        let (xy, d) = native::coordinates(source)?;
        let axis = |i: usize| {
            let v = xy[i].checked_sub(o[i].checked_mul(d)?)?;
            v.checked_mul(v)
        };
        Some((axis(0)?.checked_add(axis(1)?)?, d.checked_mul(d)?))
    };
    let (a, b) = ratio(left)?;
    let (c, d) = ratio(right)?;
    Some(a.checked_mul(d)?.cmp(&b.checked_mul(c)?))
}
