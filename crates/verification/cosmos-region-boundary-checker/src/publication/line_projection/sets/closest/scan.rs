use super::{rank::{Rank, Span}, super::super::{PublishedLineProjection as Projection, scalar::Numbers}};
use crate::error::{observe, rejected};
use core::cmp::Ordering::{Equal, Greater, Less};
use cosmos_foundation::Result;

/// 当前两段分离时，较早结束者与对侧后续行只会更远。若有公共点，
/// 已淘汰的行中不可能存在更早的接触，两个起点中的较大者即为最小公共参数。
pub(super) fn choose<'a>(
    [a, b]: [&'a Projection; 2], rank: &mut Rank<'_>, numbers: &mut Numbers<'_, '_>,
) -> Result<Span<'a>> {
    let (mut i, mut j) = (0, 0);
    let mut best = None;
    while i < a.interval_count() && j < b.interval_count() {
        observe(numbers.cancel)?;
        let x = a.interval(i).ok_or_else(rejected)?;
        let y = b.interval(j).ok_or_else(rejected)?;
        let pair = if numbers.cmp(x.end.into(), y.start.into())? == Less {
            i += 1;
            [x.end.into(), y.start.into()]
        } else if numbers.cmp(y.end.into(), x.start.into())? == Less {
            j += 1;
            [y.end.into(), x.start.into()]
        } else {
            let start = if numbers.cmp(x.start.into(), y.start.into())? == Greater { x.start } else { y.start };
            return Ok([start.into(); 2]);
        };
        if let Some(previous) = best {
            let order = rank.compare(pair, previous, numbers)?;
            if order == Greater || order == Equal && numbers.cmp(pair[0], previous[0])? != Less {
                continue;
            }
        }
        best = Some(pair);
    }
    best.ok_or_else(rejected)
}
