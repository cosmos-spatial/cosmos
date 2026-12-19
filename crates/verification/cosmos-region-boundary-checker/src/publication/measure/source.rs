use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{ArcDirection, RationalInputLimbs};
use cosmos_support_checker::PublishedSupport;

use super::super::{PublishedRegion, PublishedRegionGeometry, PublishedRegionWalk};
use crate::error::{capacity_error, observe, rejected};

#[derive(Clone, Copy)]
pub(super) enum Source<'a> {
    Region(&'a PublishedRegion),
    Wire(&'a PublishedSupport),
    Projection(&'a crate::PublishedLineProjection),
    AlgebraicProjection(&'a crate::PublishedAlgebraicProjection),
    Contacts(&'a crate::PublishedContactCurves),
    Algebraic(&'a crate::algebraic::PublishedAlgebraicRegion),
    Curves(&'a crate::algebraic::PublishedErosionCurves),
    Visits(&'a super::visits::Window<'a>),
    Run(&'a super::run_length::Run<'a>),
}

impl Source<'_> {
    pub(super) fn borrowed_bytes(self) -> Result<u64> {
        match self {
            Self::Region(value) => value.borrowed_bytes(),
            Self::Wire(value) => value.borrowed_bytes(),
            Self::AlgebraicProjection(value) => value.allocation_bytes()
                .checked_add(core::mem::size_of_val(value) as u64).ok_or_else(capacity_error),
            Self::Projection(value) => value.allocation_bytes()
                .checked_add(core::mem::size_of_val(value) as u64).ok_or_else(capacity_error),
            Self::Contacts(value) => value.borrowed_bytes(),
            Self::Algebraic(value) => value.borrowed_bytes(),
            Self::Curves(value) => value.borrowed_bytes(),
            Self::Visits(window) => window.order.borrowed_bytes(),
            Self::Run(run) => run.runs.borrowed_bytes(),
        }
    }

    pub(super) fn edge_count(self) -> usize {
        match self {
            Self::Region(value) => value.edge_count(),
            Self::Wire(value) => value.edge_count(),
            Self::Projection(value) => value.interval_count(),
            Self::AlgebraicProjection(value) => value.interval_count(),
            Self::Contacts(value) => value.curve_count(),
            Self::Algebraic(value) => value.piece_count(),
            Self::Curves(value) => value.len(),
            Self::Visits(window) => window.rows.len(),
            Self::Run(run) => run.count,
        }
    }

    pub(super) fn is_region(self) -> bool { matches!(self, Self::Region(_) | Self::Algebraic(_)) }

    pub(super) fn same(self, other: Self) -> bool {
        match (self, other) {
            (Self::Region(a), Self::Region(b)) => core::ptr::eq(a, b),
            (Self::Wire(a), Self::Wire(b)) => core::ptr::eq(a, b),
            (Self::Projection(a), Self::Projection(b)) => core::ptr::eq(a, b),
            (Self::AlgebraicProjection(a), Self::AlgebraicProjection(b)) => core::ptr::eq(a, b),
            (Self::Contacts(a), Self::Contacts(b)) => core::ptr::eq(a, b),
            (Self::Algebraic(a), Self::Algebraic(b)) => core::ptr::eq(a, b),
            (Self::Curves(a), Self::Curves(b)) => core::ptr::eq(a, b),
            (Self::Visits(a), Self::Visits(b)) => core::ptr::eq(a, b),
            (Self::Run(a), Self::Run(b)) => core::ptr::eq(a, b),
            _ => false,
        }
    }
}

/// 同一已检查游走中，两条同载体同旋向的非整弧互换相异端点，才是可直接积分的整圆。
/// 系数来自已规范化的圆记录，规范有理字段逐幅值相等即等价于相同真实圆。
/// 圆的来源归属、编号连续性、圆盘构造快路及空间相交关系均不用于判定。
pub(super) fn full_circle<'a>(
    region: &'a PublishedRegion, id: usize, walk: &PublishedRegionWalk<'_>, cancel: CancellationToken<'_>,
) -> Result<Option<(RationalInputLimbs<'a>, ArcDirection)>> {
    observe(cancel)?;
    if walk.edge_count() != 2 { return Ok(None); }
    let a = walk.edge(0).ok_or_else(rejected)?;
    let b = walk.edge(1).ok_or_else(rejected)?;
    let first = region.edge(a).ok_or_else(rejected)?;
    let second = region.edge(b).ok_or_else(rejected)?;
    let [s, t] = first.endpoints;
    if a == b || s == t || second.endpoints != [t, s] || first.walk != id || second.walk != id
        || first.successor != b || second.successor != a
    {
        return Ok(None);
    }
    let (
        PublishedRegionGeometry::Arc { h, k, radius_squared: rho, direction },
        PublishedRegionGeometry::Arc { h: x, k: y, radius_squared: r, direction: other },
    ) = (first.geometry, second.geometry) else { return Ok(None); };
    if !matches!((direction, other), (ArcDirection::Clockwise, ArcDirection::Clockwise)
        | (ArcDirection::Counterclockwise, ArcDirection::Counterclockwise))
    {
        return Ok(None);
    }
    if same_rational(h.into(), x.into(), cancel)? && same_rational(k.into(), y.into(), cancel)?
        && same_rational(rho.into(), r.into(), cancel)?
    {
        return Ok(Some((rho.into(), direction)));
    }
    Ok(None)
}

fn same_rational(a: RationalInputLimbs<'_>, b: RationalInputLimbs<'_>, cancel: CancellationToken<'_>) -> Result<bool> {
    if core::mem::discriminant(&a.sign) != core::mem::discriminant(&b.sign) { return Ok(false); }
    Ok(same_words(a.numerator, b.numerator, cancel)? && same_words(a.denominator, b.denominator, cancel)?)
}

pub(super) fn same_words(a: &[u32], b: &[u32], cancel: CancellationToken<'_>) -> Result<bool> {
    if a.len() != b.len() { return Ok(false); }
    for (u, v) in a.chunks(256).zip(b.chunks(256)) {
        observe(cancel)?;
        if u != v { return Ok(false); }
    }
    Ok(true)
}
