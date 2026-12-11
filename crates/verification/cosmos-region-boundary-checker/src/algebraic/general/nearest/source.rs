use super::{Geometry, Point as ExactPoint, source_point};
use crate::{PublishedRegion, RegionPoint, error::{capacity_error, rejected}};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_intersection::{FragmentInputLimbs, QuadraticInputLimbs};
use cosmos_pointset_checker::Point;
use cosmos_support_checker::{PublishedSupport, SupportPoint};
use core::mem::size_of_val;

/// 只读普通闭几何。几何坐标与载体沿各自既有已检发布合同。
#[derive(Clone, Copy)]
pub enum DistanceSource<'a> {
    Point(Point),
    Wire(&'a PublishedSupport),
    Region(&'a PublishedRegion),
    RegionPoint(RegionPoint<'a>),
    WirePoint(SupportPoint<'a>),
}

impl<'a> DistanceSource<'a> {
    pub(in crate::algebraic::general) fn count(self) -> usize {
        match self {
            Self::Point(_) | Self::RegionPoint(_) | Self::WirePoint(_) => 1,
            Self::Wire(wire) => wire.edge_count(),
            Self::Region(region) => region.edge_count(),
        }
    }

    pub(super) fn is_empty(self) -> bool { self.count() == 0 }

    pub(in crate::algebraic::general) fn is_point(self) -> bool {
        matches!(self, Self::Point(_) | Self::RegionPoint(_) | Self::WirePoint(_))
    }

    pub(in crate::algebraic::general) fn exact_coordinates(self) -> Option<[QuadraticInputLimbs<'a>; 2]> {
        match self {
            Self::RegionPoint(p) => Some(p.0.map(Into::into)),
            Self::WirePoint(p) => Some(p.0.map(Into::into)),
            _ => None,
        }
    }

    pub(in crate::algebraic::general) fn point_in(self, g: &mut Geometry<'_, '_>) -> Result<ExactPoint> {
        if let Self::Point(p) = self { return super::candidates::integer(g, p); }
        let coords = self.exact_coordinates().ok_or_else(rejected)?;
        import_point(g, coords)
    }

    pub(in crate::algebraic::general) fn edge(self, index: usize, cancel: CancellationToken<'_>) -> Result<FragmentInputLimbs<'a>> {
        match self {
            Self::Wire(wire) => wire.edge_input(index, cancel),
            Self::Region(region) => region.edge_input(index, cancel),
            _ => Err(rejected()),
        }
    }

    fn bytes(self) -> Result<u64> {
        match self {
            Self::Point(_) | Self::RegionPoint(_) | Self::WirePoint(_) => Ok(0),
            Self::Wire(wire) => wire.borrowed_bytes(),
            Self::Region(region) => region.borrowed_bytes(),
        }
    }

    fn words(self) -> Result<[usize; 2]> {
        match self {
            Self::Wire(wire) => wire.borrowed_word_addresses(),
            Self::Region(region) => region.borrowed_word_addresses(),
            _ => Ok([0; 2]),
        }
    }
}

/// 两个公开坐标元组可以分别拼装。只接受能精确合入同一二次域的实坐标。
pub(super) fn import_point(g: &mut Geometry<'_, '_>, coords: [QuadraticInputLimbs<'_>; 2]) -> Result<ExactPoint> {
    source_point(coords, &mut g.numbers, &mut g.eval).map_err(|error| {
        if error.code == ErrorCode::CandidateRejected { Error::new(ErrorCode::ContractMismatch) } else { error }
    })
}

pub(super) fn borrowed([a, b]: [DistanceSource<'_>; 2]) -> Result<u64> {
    let shared = match (a, b) {
        (DistanceSource::Region(a), DistanceSource::Region(b)) => core::ptr::eq(a, b),
        (DistanceSource::Wire(a), DistanceSource::Wire(b)) => core::ptr::eq(a, b),
        _ => false,
    };
    if shared { return a.bytes(); }
    if let (DistanceSource::Region(left), DistanceSource::Region(right)) = (a, b) {
        if left.shares_geometry(right) {
            return a.bytes()?.checked_add(core::mem::size_of::<PublishedRegion>() as u64).ok_or_else(capacity_error);
        }
    }
    let bytes = a.bytes()?.checked_add(b.bytes()?).ok_or_else(capacity_error)?;
    let [left, right] = [a.exact_coordinates(), b.exact_coordinates()];
    if left.is_none() && right.is_none() { return Ok(bytes); }
    let owner = if left.is_none() { a.words()? } else { b.words()? };
    let mut spans = [[0usize; 2]; 17];
    spans[0] = owner;
    let limbs = [left, right].into_iter().flatten().flatten().flat_map(|q| {
        [Some(q.center), q.radical.map(|(_, root)| root)].into_iter().flatten()
    }).flat_map(|r| [r.numerator, r.denominator]);
    for (span, words) in spans[1..].iter_mut().zip(limbs) {
        let start = words.as_ptr() as usize;
        let end = start.checked_add(size_of_val(words)).ok_or_else(capacity_error)?;
        *span = [start, end];
    }
    // 两侧可能借用同一个求交点，或点来自已整份计费的曲线／区域载荷。
    spans.sort_unstable();
    let (mut total, mut end) = (0usize, 0usize);
    for [lo, hi] in spans {
        total = total.checked_add(hi.saturating_sub(lo.max(end))).ok_or_else(capacity_error)?;
        end = end.max(hi);
    }
    let extra = total.checked_sub(owner[1] - owner[0]).ok_or_else(capacity_error)?;
    bytes.checked_add(extra as u64).ok_or_else(capacity_error)
}
