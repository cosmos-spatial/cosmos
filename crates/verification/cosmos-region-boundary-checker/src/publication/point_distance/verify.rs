use super::{
    certify::{self, Certificate}, entry::{Computational, OUTSIDE, ZERO}, evaluate::{integer, rational},
    exterior::{Exterior, Seed}, result, scope::Scope, support::Support, target::Target,
    super::{line_projection::scalar::{Numbers, Value, identical_value}, payload::Directory},
};
use crate::{PublishedRegion, error::{capacity_error, observe, rejected, require}};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::RationalInputLimbs;
use cosmos_pointset_checker::Point;
use cosmos_runtime::ResourceLedger;
use core::cmp::Ordering::{Equal, Greater, Less};

pub(super) fn verify(
    source: &PublishedRegion, points: &[Point], target: Target, locations: Option<&[u8]>, scopes: Option<&[Option<usize>]>,
    exterior: Option<(&Exterior<'_>, &[Option<Seed>])>, actual: Directory<'_>,
    mut calc: Option<&mut Computational<'_, '_>>, ledger: &ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<usize> {
    actual.verify()?;
    require(actual.count == points.len())?;
    match (target, locations, scopes) {
        (Target::Material, Some(locations), Some(scopes)) =>
            require(locations.len() == points.len() && scopes.len() == points.len())?,
        (Target::Boundary, None, None) => (),
        _ => return Err(rejected()),
    }
    if let Some((index, seeds)) = exterior {
        require(points.len() > 1 && seeds.len() == points.len())?;
        index.verify(source, target, ledger, cancel)?;
    }
    let mut certificate = Certificate::new(ledger)?;
    let mut checked_edges = 0usize;
    for (i, &point) in points.iter().enumerate() {
        observe(cancel)?;
        let hole = scopes.and_then(|scopes| scopes[i]);
        let seed = exterior.and_then(|(_, seeds)| seeds[i]);
        let xy = [point.x(), point.y()];
        let read = result::read(Directory { count: actual.count, words: actual.words }, i)?;
        require(read.query == xy)?;
        if source.edge_count() == 0 {
            require(read.nearest.is_none() && hole.is_none() && seed.is_none())?;
            continue;
        }
        let nearest = read.nearest.ok_or_else(rejected)?;
        nearest.validate_records(cancel)?;
        let distance = nearest.squared_distance.into();
        let words = xy.map(|axis| [axis.unsigned_abs()]);
        let q = core::array::from_fn(|i| integer(xy[i], &words[i]));
        if locations.is_some_and(|values| values[i] != OUTSIDE) {
            require(hole.is_none() && seed.is_none())?;
            verify_zero(&nearest, q.map(rational), cancel)?;
            continue;
        }
        certificate.clear();
        let calc = calc.as_deref_mut().ok_or_else(rejected)?;
        let order = calc.numbers.cmp(rational(ZERO), distance)?;
        let zero = order == Equal;
        require(order == Less || (target == Target::Boundary && zero))?;
        if zero { verify_zero(&nearest, q.map(rational), cancel)?; }
        if let Some(component) = hole { require(calc.rays()?.in_hole(source, component, xy, true, cancel)?)?; }
        if let Some((tree, _)) = exterior {
            require(hole.is_none())?;
            let upper = tree.verify_seed(seed.ok_or_else(rejected)?, xy)?;
            check_upper(distance, upper, &mut calc.numbers)?;
        }
        let mut zero_witness = false;
        let edges = calc.visit(source, Scope::select(hole, seed), exterior.map(|(index, _)| index), xy, q, true, |d2, support, numbers| {
            match numbers.cmp(d2, distance)? {
                Less => Err(rejected()),
                Equal => {
                    require(identical_value(d2, distance, cancel)?)?;
                    if zero {
                        let Support::Point(point) = support else { return Err(rejected()); };
                        for (a, b) in point.into_iter().zip(q.map(rational)) { require(identical_value(a, b, cancel)?)?; }
                        zero_witness = true;
                        Ok(())
                    } else {
                        certificate.source(support, q.map(rational), numbers)
                    }
                }
                _ => Ok(()),
            }
        })?;
        checked_edges = checked_edges.checked_add(edges).ok_or_else(capacity_error)?;
        if zero { require(zero_witness)?; }
        else { certificate.verify(&nearest, q.map(rational), &mut calc.numbers)?; }
    }
    Ok(checked_edges)
}

fn verify_zero(nearest: &result::NearestMaterial<'_>, q: [Value<'_>; 2], cancel: CancellationToken<'_>) -> Result<()> {
    require(identical_value(nearest.squared_distance.into(), rational(ZERO), cancel)?)?;
    require(nearest.point_count() == 1 && nearest.arc_count() == 0)?;
    certify::same_point(nearest.points().next().ok_or_else(rejected)?, q, cancel)
}

fn check_upper(distance: Value<'_>, upper: u128, numbers: &mut Numbers<'_, '_>) -> Result<()> {
    use cosmos_numeric::IntegerSign::Positive;
    let words = core::array::from_fn::<_, 4, _>(|i| (upper >> (32 * i)) as u32);
    let count = (128 - upper.leading_zeros()).div_ceil(32) as usize;
    let upper = if upper == 0 { ZERO }
    else { RationalInputLimbs { sign: Positive, numerator: &words[..count], denominator: &[1] } };
    require(numbers.cmp(distance, rational(upper))? != Greater)
}
