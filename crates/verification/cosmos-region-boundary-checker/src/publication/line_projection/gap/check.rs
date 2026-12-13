//! 逆序合并两个起点流，只看相邻异源对，实际候选是最后交付的内联次序。
use super::{sign::Limit, super::{ProjectedInterval, PublishedLineProjection as Projection, scalar::Numbers}};
use crate::error::{observe, rejected, require};
use core::cmp::Ordering::{self, Equal, Greater, Less};
use cosmos_foundation::Result;

/// A 的起点早于 B 且二者相交时，A 覆盖 B 的起点。A 之后紧邻的行不可能
/// 与 A 同源，也与 A 相交。若全部分离，最短异源对之间插入任一行都能缩短距离。
/// 两个非空序列必有异源切换，单点也保留为一行。同起点优先取第二份输入。
pub(super) fn verify(
    inputs: [&Projection; 2], actual: Option<Ordering>, mut cut: Option<Limit<'_>>, numbers: &mut Numbers<'_, '_>,
) -> Result<()> {
    let mut remaining = inputs.map(Projection::interval_count);
    let mut last: Option<(usize, ProjectedInterval<'_>)> = None;
    let mut best = None;
    while remaining != [0, 0] {
        observe(numbers.cancel)?;
        let mut row = [None, None];
        for side in 0..2 {
            if remaining[side] > 0 {
                row[side] = Some(inputs[side].interval(remaining[side] - 1).ok_or_else(rejected)?);
            }
        }
        let side = match &row {
            [Some(a), Some(b)] => usize::from(numbers.wide_cmp(a.start.into(), b.start.into())? != Greater),
            [Some(_), None] => 0,
            [None, Some(_)] => 1,
            _ => return Err(rejected()),
        };
        remaining[side] -= 1;
        let left = row[side].take().ok_or_else(rejected)?;
        if let Some((other, right)) = last && other != side {
            let order = if numbers.wide_cmp(left.end.into(), right.start.into())? == Less {
                match &mut cut {
                    None => Greater,
                    Some(limit) => limit.squared(left.end.into(), right.start.into(), numbers)?,
                }
            } else if cut.is_some() { Less } else { Equal };
            best = Some(best.unwrap_or(Greater).min(order));
        }
        last = Some((side, left));
    }
    require(best.is_some() && best == actual)
}
