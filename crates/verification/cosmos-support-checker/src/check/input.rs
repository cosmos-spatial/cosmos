use crate::{pair_scan::PairSource, SupportPoint, error::{observe, overflow, rejected, require}, payload::Payload};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{ArcDirection, ContourClosure, ContourInput, PointInput, PrimitiveFragment, QualifiedContours, SourceDirection, SupportPredicates};
use core::cmp::Ordering;

use super::Numbers;

/// 只从权威轮廓按提交次序生成原始出现映射，独立于候选的事件编号和来源表。
pub(super) struct Input<'a, 'b, 'n, 'd> {
    contours: &'a [ContourInput<'b, 'n, 'd>],
    mapping: &'a [u64],
    qualification: Option<QualifiedContours<'a, 'b, 'n, 'd>>,
}

impl<'a, 'b, 'n, 'd> Input<'a, 'b, 'n, 'd> {
    pub fn new(data: Payload<'_>, contours: &'a [ContourInput<'b, 'n, 'd>], qualification: Option<QualifiedContours<'a, 'b, 'n, 'd>>, mapping: &'a mut [u64], cancel: CancellationToken<'_>) -> Result<Self> {
        require(data.shape.contours == contours.len() && data.shape.sources == mapping.len())?;
        if let Some(fact) = qualification { require(core::ptr::eq(fact.contours(), contours))?; }
        let mut next = 0;
        for (contour, row) in contours.iter().enumerate() {
            observe(cancel)?;
            require(data.contour(contour)? == (next, matches!(row.closure, ContourClosure::Closed)))?;
            for fragment in 0..row.fragments.len() {
                observe(cancel)?;
                *mapping.get_mut(next).ok_or_else(rejected)? = pack(contour, fragment)?;
                next += 1;
            }
        }
        require(next == mapping.len())?;
        Ok(Self { contours, mapping, qualification })
    }

    pub fn len(&self) -> usize { self.mapping.len() }

    pub fn pair_source(&self, source: usize) -> Result<PairSource<'b, 'n, 'd>> {
        let (contour, fragment) = unpack(*self.mapping.get(source).ok_or_else(rejected)?);
        match self.qualification {
            Some(facts) => Ok(PairSource::Qualified(facts.fragment(contour, fragment).ok_or_else(rejected)?)),
            None => Ok(PairSource::Raw(self.contours[contour].fragments[fragment])),
        }
    }

    pub fn get(&self, source: usize) -> Result<PrimitiveFragment<'b, 'n, 'd>> {
        let (contour, fragment) = unpack(*self.mapping.get(source).ok_or_else(rejected)?);
        Ok(self.contours[contour].fragments[fragment])
    }
}

pub(crate) fn pack(first: usize, last: usize) -> Result<u64> {
    let first = u32::try_from(first).map_err(|_| overflow())?;
    let last = u32::try_from(last).map_err(|_| overflow())?;
    Ok((u64::from(first) << 32) | u64::from(last))
}

pub(crate) fn unpack(key: u64) -> (usize, usize) {
    ((key >> 32) as usize, (key as u32) as usize)
}

/// 以真实输入端点建立其正向区间及相对方向，输入本身的闭支撑已经合格。
pub(crate) fn source_interval<'a>(
    fragment: PrimitiveFragment<'a, '_, '_>,
    numbers: &mut Numbers<'_, '_>,
) -> Result<([SupportPoint<'a>; 2], SourceDirection)> {
    let (ends, direction) = ordered_source(fragment, &mut numbers.predicates)?;
    Ok((ends.map(SupportPoint::from_input), direction))
}

/// 直线沿真实点字典序，圆弧沿逆时针方向，返回正向原端点与其相对方向。
pub(crate) fn ordered_source<'a, 'n, 'd>(
    fragment: PrimitiveFragment<'a, 'n, 'd>, predicates: &mut SupportPredicates<'_, '_>,
) -> Result<([PointInput<'a, 'n, 'd>; 2], SourceDirection)> {
    let (ends, reverse) = match fragment {
        PrimitiveFragment::Arc { endpoints, direction, .. } => (
            endpoints, matches!(direction, ArcDirection::Clockwise),
        ),
        PrimitiveFragment::Segment { endpoints: [start, end], .. } => {
            ([start, end], predicates.points(start, end, None)? == Ordering::Greater)
        }
    };
    Ok(if reverse {
        ([ends[1], ends[0]], SourceDirection::Reverse)
    } else {
        (ends, SourceDirection::Forward)
    })
}
