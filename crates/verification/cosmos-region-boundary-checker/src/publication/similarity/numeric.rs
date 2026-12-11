use super::super::{
    PublishedRegionGeometry, RegionPoint, encode::Writer, payload::Payload, separate::compare::{terms, width},
};
use crate::error::{capacity_error, observe, rejected};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_intersection::{
    FragmentIntersectionPoint, PointInput, RationalCircleInput, RationalInputLimbs, RationalLineInput,
    check_quadratic_input, check_rational_input, RationalSimilarity,
};
use cosmos_numeric::{FieldStorage, IntegerSign, NaturalCapacity, QuadraticBranch, QuadraticRef, RationalRef};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

/// 顺序重借有理和二次描述。各视图只借原幅值，公共暂存可立即重借。
pub(super) struct Read<'l, 'c> {
    natural: NaturalCapacity,
    scratch: NaturalCapacity,
    work: BudgetedScratch<'l, u32>,
    pub(super) cancel: CancellationToken<'c>,
}

impl<'l, 'c> Read<'l, 'c> {
    pub(super) fn new(bits: u64, ledger: &'l ResourceLedger, cancel: CancellationToken<'c>) -> Result<Self> {
        let natural = NaturalCapacity::for_max_bits(bits)?;
        let scratch = NaturalCapacity::for_max_bits(bits.checked_add(1).ok_or_else(capacity_error)?)?;
        let words = scratch.limb_capacity().checked_mul(4).ok_or_else(capacity_error)?;
        let work = BudgetedScratch::try_allocate_filled(ledger, words, 0, cancel)?;
        Ok(Self { natural, scratch, work, cancel })
    }

    pub(super) fn rational<'n>(&mut self, input: RationalInputLimbs<'n>) -> Result<RationalRef<'n, 'n>> {
        check_rational_input(input, self.work.as_mut_slice(), &self.natural, &self.scratch, self.cancel)
    }

    pub(super) fn geometry<'n>(&mut self, geom: PublishedRegionGeometry<'n>) -> Result<[RationalRef<'n, 'n>; 3]> {
        let [a, b, c] = terms(geom);
        Ok([self.rational(a.into())?, self.rational(b.into())?, self.rational(c.into())?])
    }

    pub(super) fn point<'n>(&mut self, point: RegionPoint<'n>) -> Result<BorrowedPoint<'n>> {
        let mut axis = |value: super::super::RegionCoordinate<'n>| {
            let center = self.rational(value.center().into())?;
            let radical = value.radical().map(|(branch, root)| self.rational(root.into()).map(|r| (branch, r))).transpose()?;
            Ok::<_, Error>(Coordinate { center, radical })
        };
        let [x, y] = point.0;
        Ok(BorrowedPoint([axis(x)?, axis(y)?]))
    }
}

struct Coordinate<'n> {
    center: RationalRef<'n, 'n>,
    radical: Option<(QuadraticBranch, RationalRef<'n, 'n>)>,
}

pub(super) struct BorrowedPoint<'n>([Coordinate<'n>; 2]);

impl<'n> BorrowedPoint<'n> {
    pub(super) fn view<'s>(&'s self, read: &mut Read<'_, '_>) -> Result<[QuadraticRef<'s, 'n, 'n>; 2]> {
        let mut axis = |value: &'s Coordinate<'n>| {
            check_quadratic_input(&value.center, value.radical.as_ref().map(|(b, r)| (*b, r)),
                read.work.as_mut_slice(), read.cancel)
        };
        let [x, y] = &self.0;
        Ok([axis(x)?, axis(y)?])
    }
}

pub(super) fn point_view<'s, 'n>([x, y]: &'s [QuadraticRef<'s, 'n, 'n>; 2]) -> PointInput<'s, 'n, 'n> {
    PointInput { x, y }
}

pub(super) fn circle<'s, 'n>([h, k, radius_squared]: &'s [RationalRef<'n, 'n>; 3]) -> RationalCircleInput<'s, 'n, 'n> {
    RationalCircleInput { h, k, radius_squared }
}

pub(super) fn line<'s, 'n>([a, b, c]: &'s [RationalRef<'n, 'n>; 3]) -> RationalLineInput<'s, 'n, 'n> {
    RationalLineInput { a, b, c }
}

pub(super) fn point_bits(point: RegionPoint<'_>) -> u64 {
    point.0.into_iter().map(|v| width(v.center()).max(v.radical().map_or(0, |(_, r)| width(r))))
        .max().unwrap_or(1)
}

pub(super) fn geometry_bits(geometry: PublishedRegionGeometry<'_>) -> u64 {
    terms(geometry).map(width).into_iter().max().unwrap_or(1)
}

/// 每个冻结字段只读真实幅值的有效高字，线性计划无分配。
pub(super) fn input_bits(data: &Payload<'_>, cancel: CancellationToken<'_>) -> Result<u64> {
    let mut bits = 1;
    for i in 0..data.shape.points {
        observe(cancel)?;
        bits = bits.max(point_bits(data.point(i)?));
    }
    for i in 0..data.shape.edges {
        observe(cancel)?;
        bits = bits.max(geometry_bits(data.edge(i)?.geometry));
    }
    Ok(bits)
}

pub(super) fn parameter_bits(inputs: [RationalInputLimbs<'_>; 4]) -> Result<u64> {
    // 只看长度。首个幅值读取及判断互素性发生在账目建立后。
    let n = inputs.iter().flat_map(|v| [v.numerator.len(), v.denominator.len()]).max().ok_or_else(rejected)?;
    u64::try_from(n).map_err(|_| capacity_error())?.checked_mul(32).ok_or_else(capacity_error)
}

pub(super) fn parameters<'n>(inputs: [RationalInputLimbs<'n>; 4], read: &mut Read<'_, '_>) -> Result<[RationalRef<'n, 'n>; 4]> {
    let [a, b, tx, ty] = inputs;
    let mut check = |value| read.rational(value).map_err(|error| {
        if error.code == ErrorCode::CandidateRejected || error.code == ErrorCode::InternalInvariantViolation {
            Error::new(ErrorCode::ContractMismatch)
        } else { error }
    });
    Ok([check(a)?, check(b)?, check(tx)?, check(ty)?])
}

/// 单一隔离暂存，重复用于点、线、圆。直接公式的宽度由 §4.28 界给出。
pub(super) struct Image<'l> {
    width: usize,
    work: BudgetedScratch<'l, u32>,
}

impl<'l> Image<'l> {
    pub(super) fn new(source_bits: u64, parameter_bits: u64, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>) -> Result<Self> {
        let h = source_bits.checked_mul(4).and_then(|n| n.checked_add(4)).ok_or_else(capacity_error)?.max(parameter_bits);
        let bits = h.checked_add(1).and_then(|n| n.checked_mul(64))
            .and_then(|n| n.checked_add(1)?.checked_mul(16)).ok_or_else(capacity_error)?;
        let width = NaturalCapacity::for_max_bits(bits)?.limb_capacity();
        let words = FieldStorage::<10>::words([width; 10], width)?;
        let work = BudgetedScratch::try_allocate_filled(ledger, words, 0, cancel)?;
        Ok(Self { width, work })
    }

    pub(super) fn point(
        &mut self, transform: &RationalSimilarity<'_, '_, '_>, source: PointInput<'_, '_, '_>,
        out: &mut Writer<'_, '_>, cancel: CancellationToken<'_>,
    ) -> Result<()> {
        let w = self.width;
        let (amplitude, work) = self.work.as_mut_slice().split_at_mut(8 * w);
        let FieldStorage { slots: [xc, xr, yc, yr], .. } = FieldStorage::from_buffer(amplitude, [w; 4], 0)?;
        let mut storage = FieldStorage::from_buffer(work, [w; 6], w)?;
        let point = transform.point_image(source, [[xc, xr], [yc, yr]], &mut storage, cancel)?;
        out.point(FragmentIntersectionPoint::Constructed(&point))
    }

    pub(super) fn geometry(
        &mut self, transform: &RationalSimilarity<'_, '_, '_>, source: PublishedRegionGeometry<'_>,
        input: &[RationalRef<'_, '_>; 3], out: &mut Writer<'_, '_>, cancel: CancellationToken<'_>,
    ) -> Result<()> {
        let w = self.width;
        let (amplitude, work) = self.work.as_mut_slice().split_at_mut(6 * w);
        let FieldStorage { slots, .. } = FieldStorage::from_buffer(amplitude, [w; 3], 0)?;
        use cosmos_intersection::ArcDirection::{Clockwise, Counterclockwise};
        match source {
            PublishedRegionGeometry::Segment { .. } => {
                out.word(0)?;
                let mut storage = FieldStorage::from_buffer(work, [w; 7], w)?;
                let result = transform.line_image(line(input), slots, &mut storage, cancel)?;
                let RationalLineInput { a, b, c } = result.as_input();
                for value in [a, b, c] { out.rational(value)?; }
            }
            PublishedRegionGeometry::Arc { direction, .. } => {
                out.word(match direction { Clockwise => 1, Counterclockwise => 2 })?;
                let mut storage = FieldStorage::from_buffer(work, [w; 3], w)?;
                let result = transform.circle_image(circle(input), slots, &mut storage, cancel)?;
                let RationalCircleInput { h, k, radius_squared } = result.as_input();
                for value in [h, k, radius_squared] { out.rational(value)?; }
            }
        }
        Ok(())
    }

    /// 采用唯一有理平方根或带符号非平方根表示精确左右锚点。
    pub(super) fn anchor(
        &mut self, circle: RationalCircleInput<'_, '_, '_>, right: bool, out: &mut Writer<'_, '_>,
        cancel: CancellationToken<'_>,
    ) -> Result<()> {
        use cosmos_numeric::FieldArithmetic;
        let w = self.width;
        let FieldStorage { slots: [root, center], mut arithmetic } =
            FieldStorage::from_buffer(self.work.as_mut_slice(), [w; 2], w)?;
        let mut ops = FieldArithmetic { workspace: &mut arithmetic, cancel };
        if let Some(root) = ops.sqrt(circle.radius_squared, root)? {
            let x = if right { ops.add(circle.h, &root, center)? } else { ops.sub(circle.h, &root, center)? };
            out.coordinate(&x, None)?;
        } else {
            let branch = if right { QuadraticBranch::Positive } else { QuadraticBranch::Negative };
            out.coordinate(circle.h, Some((branch, circle.radius_squared)))?;
        }
        out.coordinate(circle.k, None)
    }
}

pub(super) fn integer_input(n: i64, words: &[u32; 2]) -> RationalInputLimbs<'_> {
    let len = (64u32 - n.unsigned_abs().leading_zeros()).div_ceil(32) as usize;
    let sign = if n == 0 { IntegerSign::Zero } else if n < 0 { IntegerSign::Negative } else { IntegerSign::Positive };
    RationalInputLimbs { sign, numerator: &words[..len], denominator: &[1] }
}
