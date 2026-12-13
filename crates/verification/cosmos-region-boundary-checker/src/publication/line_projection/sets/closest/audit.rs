use super::{rank::{Rank, Span}, super::super::{
    ProjectedInterval, PublishedLineProjection as Projection, result::Output,
    scalar::{Numbers, identical_value},
}};
use crate::error::{observe, rejected, require};
use core::cmp::Ordering::{Greater, Less};
use cosmos_foundation::Result;

/// 从两个非空源的末行按起点逆序归并。在相邻异源行中，最早接触一定出现，
/// 严格分离时最近行必相邻。反向遇到的同宽段左端只会更早，等号也更新。
/// 目录和全帧由调用方先核验。候选仅参加字级核对，不作为比较依据。
pub(super) fn verify(
    inputs: [&Projection; 2], data: &Output<'_>, rank: &mut Rank<'_>, numbers: &mut Numbers<'_, '_>,
) -> Result<()> {
    require(data.count == 1)?;
    let mut remaining = inputs.map(Projection::interval_count);
    let mut previous: Option<(usize, ProjectedInterval<'_>)> = None;
    let mut best: Option<Span<'_>> = None;
    let mut contact = None;
    while remaining != [0, 0] {
        observe(numbers.cancel)?;
        let mut rows = [None, None];
        for side in 0..2 {
            if let Some(i) = remaining[side].checked_sub(1) {
                rows[side] = Some(inputs[side].interval(i).ok_or_else(rejected)?);
            }
        }
        let side = match &rows {
            [Some(a), Some(b)] => usize::from(numbers.wide_cmp(a.start.into(), b.start.into())? != Greater),
            [Some(_), None] => 0,
            [None, Some(_)] => 1,
            _ => return Err(rejected()),
        };
        remaining[side] -= 1;
        let left = rows[side].take().ok_or_else(rejected)?;
        if let Some((other, right)) = previous && other != side {
            let to = right.start.into();
            let from = left.end.into();
            if numbers.wide_cmp(from, to)? != Less {
                contact = Some(to);
            } else if contact.is_none() {
                let pair = [from, to];
                if let Some(old) = best {
                    if rank.compare(old, pair, numbers)? != Less { best = Some(pair); }
                } else {
                    best = Some(pair);
                }
            }
        }
        previous = Some((side, left));
    }
    let expected = match contact {
        Some(value) => [value; 2],
        None => best.ok_or_else(rejected)?,
    };
    let actual = data.interval(0)?;
    require(actual.is_point == contact.is_some())?;
    require(identical_value(actual.start.into(), expected[0], numbers.cancel)?
        && identical_value(actual.end.into(), expected[1], numbers.cancel)?)
}
