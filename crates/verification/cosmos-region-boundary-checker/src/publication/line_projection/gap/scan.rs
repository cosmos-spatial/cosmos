//! 正向双游标，保留当前已核最小次序。
use super::{sign::Limit, super::{PublishedLineProjection as Projection, scalar::Numbers}};
use crate::error::{observe, rejected};
use core::cmp::Ordering::{self, Equal, Greater, Less};
use cosmos_foundation::Result;

/// 两个非空目录各自按参数严格分离。严格靠左段和另一目录后续区间只会更远，
/// 因而只推进这一段。等号后仍继续，避免遮蔽后续更近的见证。
pub(super) fn compare(
    [a, b]: [&Projection; 2], mut cut: Option<Limit<'_>>, numbers: &mut Numbers<'_, '_>,
) -> Result<Ordering> {
    let (mut i, mut j) = (0, 0);
    let mut best = Greater;
    while i < a.interval_count() && j < b.interval_count() {
        observe(numbers.cancel)?;
        let x = a.interval(i).ok_or_else(rejected)?;
        let y = b.interval(j).ok_or_else(rejected)?;
        let (left, right) = if numbers.cmp(x.end.into(), y.start.into())? == Less {
            i += 1;
            (x.end, y.start)
        } else if numbers.cmp(y.end.into(), x.start.into())? == Less {
            j += 1;
            (y.end, x.start)
        } else {
            return Ok(if cut.is_some() { Less } else { Equal });
        };
        if let Some(limit) = &mut cut {
            best = best.min(limit.direct(left.into(), right.into(), numbers)?);
            if best == Less { break; }
        }
    }
    Ok(best)
}
