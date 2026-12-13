//! 用原段的方向导数核对投影，用一项待证最小值反查整个并列集合。

use super::super::{ClearanceFootKind, ClearanceSupport, map::feet};
use crate::error::{rejected, require};
use core::cmp::Ordering::{self, Equal, Greater, Less};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_region_boundary::segment_profile::{Landmarks, Query};
use cosmos_support_checker::DirectedFragment::{Arc, Segment};

type XY = [i128; 2];

/// 直接由原端点作凸组合，不从生成端接收位置和方向符号。
#[derive(Clone, Copy)]
pub(super) struct Sample {
    pub xy: XY,
    pub kind: ClearanceFootKind,
}

/// 确认端点、严格递增、每个必要投影均出现，且没有无来源的内部项。
/// Q≤8×10¹⁸，位置分量≤10⁹Q，点积绝对值≤6.4×10³⁷。
pub(super) fn samples(
    query: Query, list: &Landmarks, cancel: CancellationToken<'_>,
) -> Result<(i128, [Sample; 5])> {
    let [a,b] = query.path().map(|p| [i128::from(p.x()),i128::from(p.y())]);
    let v = [b[0]-a[0],b[1]-a[1]];
    let q = v[0]*v[0]+v[1]*v[1];
    let ns = list.n.get(..list.len).ok_or_else(rejected)?;
    require(q > 0 && ns.first() == Some(&0) && ns.last() == Some(&q))?;
    require(ns.windows(2).all(|ab| ab[0] < ab[1]))?;
    let mut points = [Sample { xy: [0;2], kind: ClearanceFootKind::Point }; 5];
    for (p,&n) in points.iter_mut().zip(ns) {
        p.xy = [0,1].map(|i| (q-n)*a[i] + n*b[i]);
    }

    // 对任一 H，平方距离严格凸。左端导数非负、右端导数非正或内部导数为零，
    // 恰好有一项可核销。多个 H 可使用同一项，端点以自身为必要来源。
    let mut used = 1u8 | 1 << (ns.len()-1);
    let mut account = |h: [i32; 2]| -> Result<()> {
        for (i,p) in points[..ns.len()].iter().enumerate() {
            let order = sign(p.xy,q,h,v);
            if order == Equal || i == 0 && order == Greater || i+1 == ns.len() && order == Less {
                used |= 1 << i;
                return Ok(());
            }
        }
        Err(rejected())
    };
    match query.target() {
        ClearanceSupport::Point(p) | ClearanceSupport::Circle { center: p, .. } => account([p.x(),p.y()])?,
        ClearanceSupport::Fragment(f) => {
            if let Arc { center, .. } = f { account(center)?; }
            let (Segment { start, end } | Arc { start, end, .. }) = f;
            account(end)?;
            account(start)?;
        }
    }
    require(used == (1 << ns.len())-1)?;
    for p in &mut points[..ns.len()] {
        p.kind = kind(p.xy,q,query.target(),cancel)?;
    }
    Ok((q,points))
}

/// 调用者保证 x/q 是原段上的 P0 凸组合。静止情形直接使用 A 和分母 1。
pub(super) fn kind(
    x: XY, q: i128, target: ClearanceSupport, cancel: CancellationToken<'_>,
) -> Result<ClearanceFootKind> {
    feet::verified_kind(target, &mut |o,d| {
        require(o.iter().all(|x| x.unsigned_abs() <= 1_000_000_000))?;
        require(d.iter().all(|x| x.unsigned_abs() <= 2_000_000_000))?;
        Ok(sign(x,q,o,d.map(i128::from)))
    }, cancel)
}

fn sign(x: XY, q: i128, h: [i32; 2], v: XY) -> Ordering {
    let term = |i: usize| (x[i]-q*i128::from(h[i]))*v[i];
    (term(0)+term(1)).cmp(&0)
}

/// 以最后一个声明获胜的位置为参照。前方及后方都不允许有更小者或未登记等号。
pub(in crate::segment_profile) fn winners(
    len: usize, mask: u8, mut compare: impl FnMut(usize,usize) -> Result<Ordering>,
) -> Result<()> {
    require((2..=6).contains(&len) && mask != 0 && mask >> len == 0)?;
    let witness = (u8::BITS-1-mask.leading_zeros()) as usize;
    for i in (0..len).rev() {
        if i == witness { continue; }
        let expected = if mask & (1 << i) == 0 { Greater } else { Equal };
        require(compare(i,witness)? == expected)?;
    }
    Ok(())
}
