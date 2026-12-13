//! 投影时按原始编号读取独立点。每次只为当前整点保留两字幅值。
use super::scalar::Value;
use crate::{PublishedIsolatedContacts, error::{capacity_error, observe, rejected}};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::RationalInputLimbs;
use cosmos_numeric::IntegerSign;
use cosmos_pointset_checker::{Point, PointSet};
use cosmos_support_checker::PublishedSupportContacts;

#[derive(Clone, Copy)]
pub(super) enum Points<'a> {
    Empty,
    Contacts(&'a PublishedIsolatedContacts),
    Wire(&'a PublishedSupportContacts),
    Integers(&'a PointSet),
    Single(Point),
}

impl Points<'_> {
    pub(super) fn count(self) -> Result<usize> {
        match self {
            Self::Empty => Ok(0),
            Self::Single(_) => Ok(1),
            Self::Contacts(points) => Ok(points.point_count()),
            Self::Wire(points) => Ok(points.point_count()),
            Self::Integers(points) => usize::try_from(points.len()).map_err(|_| capacity_error()),
        }
    }

    pub(super) fn borrow(self) -> Result<(u64, [usize; 2])> {
        match self {
            Self::Empty | Self::Single(_) => Ok((0, [0, 0])),
            Self::Contacts(p) => Ok((p.borrowed_bytes()?, p.borrowed_allocation_ranges()?[0])),
            Self::Wire(p) => Ok((p.borrowed_bytes()?, p.borrowed_allocation_ranges()?[0])),
            Self::Integers(p) => Ok((p.borrowed_bytes()?, p.borrowed_allocation_ranges()?[0])),
        }
    }

    /// 普通孤点的有理中心和两个带号根内数都可能决定工作位长。
    pub(super) fn bits(self, cancel: CancellationToken<'_>) -> Result<u64> {
        match self {
            Self::Empty => return Ok(1),
            Self::Integers(_) | Self::Single(_) => return Ok(32),
            Self::Contacts(_) | Self::Wire(_) => {}
        }
        let mut words = 1;
        for i in 0..self.count()? {
            observe(cancel)?;
            let mut scratch = [0; 2];
            for v in self.read(i, &mut scratch)? {
                for r in [Some(v.center), v.radical.map(|(_, root)| root)].into_iter().flatten() {
                    words = words.max(r.numerator.len()).max(r.denominator.len());
                }
            }
        }
        (words as u64).checked_mul(32).ok_or_else(capacity_error)
    }

    /// 按已核目录直接读取一点，整数分量以分母 1 进入真实端点数域。
    pub(super) fn read<'v>(&'v self, i: usize, words: &'v mut [u32; 2]) -> Result<[Value<'v>; 2]> {
        match *self {
            Self::Empty => Err(rejected()),
            Self::Contacts(p) => Ok(p.point(i).ok_or_else(rejected)?.0.map(Into::into)),
            Self::Wire(p) => Ok(p.point(i).ok_or_else(rejected)?.0.map(Into::into)),
            Self::Integers(p) => {
                let point = p.get(u64::try_from(i).map_err(|_| capacity_error())?)?;
                Ok(integer_coordinates(point, words))
            }
            Self::Single(point) if i == 0 => Ok(integer_coordinates(point, words)),
            Self::Single(_) => Err(rejected()),
        }
    }
}

/// 点按值进入。只借用当前调用提供的两个幅值字，零分子的幅值为空。
fn integer_coordinates(point: Point, words: &mut [u32; 2]) -> [Value<'_>; 2] {
    let xy = [point.x(), point.y()];
    *words = xy.map(i32::unsigned_abs);
    core::array::from_fn(|k| {
        let sign = match xy[k].cmp(&0) {
            core::cmp::Ordering::Less => IntegerSign::Negative,
            core::cmp::Ordering::Equal => IntegerSign::Zero,
            core::cmp::Ordering::Greater => IntegerSign::Positive,
        };
        let numerator = &words[k..k + usize::from(xy[k] != 0)];
        Value { center: RationalInputLimbs { sign, numerator, denominator: &[1] }, radical: None }
    })
}
