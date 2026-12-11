use super::{DistanceSource, Geometry, Numbers, source};
use crate::algebraic::general::{geometry::SourceEdge, numbers::ValueRef, topology::borrowed_edge};
use crate::{PublishedRegion, error::{capacity_error, observe, require}};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{ArcDirection, QuadraticInputLimbs};
use cosmos_runtime::ResourceLedger;

/// 判断代数查询点是否在普通闭材料内。材料内部和闭边界均可作为同一点对。
pub(super) fn contained<'a>(
    [a, b]: [DistanceSource<'a>; 2], ledger: &ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<Option<[QuadraticInputLimbs<'a>; 2]>> {
    let (point, region) = match (a, b) {
        (DistanceSource::Region(r), point) | (point, DistanceSource::Region(r)) => (point, r),
        _ => return Ok(None),
    };
    let Some(coords) = point.exact_coordinates() else { return Ok(None); };
    Ok(contains(region, coords, ledger, cancel)?.then_some(coords))
}

/// 按边界定向累计沿正 x 射线的半开穿越数，先确认闭支撑关联。
/// `coords` 的两个分量换到共同二次域。真实弧临时分成单调象限段，保持原方向。
/// M 为实际边数，时间为 O(M) 次精确谓词，暂存只随点及单边最大位宽增长。
fn contains(
    region: &PublishedRegion, coords: [QuadraticInputLimbs<'_>; 2], ledger: &ResourceLedger,
    cancel: CancellationToken<'_>,
) -> Result<bool> {
    let mut g = Geometry::new(ledger, cancel)?;
    let [x, y] = source::import_point(&mut g, coords)?;
    let point = core::mem::replace(&mut g.numbers, Numbers::new(ledger)?);
    let p = [point.get(x)?, point.get(y)?];
    let mut winding = 0i64;
    for id in 0..region.edge_count() {
        observe(cancel)?;
        let edge = SourceEdge::read(region, id, &mut g.numbers, &mut g.eval)?;
        if let Some(direction) = edge.arc {
            let (points, len) = g.split_arc(edge.carrier, edge.endpoints, direction)?;
            let forward = matches!(direction, ArcDirection::Counterclockwise);
            for pair in points[..len].windows(2) {
                let ends = if forward { [pair[0], pair[1]] } else { [pair[1], pair[0]] };
                if accumulate(&mut g, edge, ends, p, &mut winding)? { return Ok(true); }
            }
        } else if accumulate(&mut g, edge, edge.endpoints, p, &mut winding)? {
            return Ok(true);
        }
        g.numbers = Numbers::new(ledger)?;
    }
    require((0..=1).contains(&winding))?;
    Ok(winding != 0)
}

fn accumulate(
    g: &mut Geometry<'_, '_>, edge: SourceEdge, ends: [[super::Value; 2]; 2], p: [ValueRef<'_>; 2], winding: &mut i64,
) -> Result<bool> {
    let [a, b, c] = edge.carrier.coefficients();
    let [[x, y], [u, v]] = ends;
    let get = |value| g.numbers.get(value);
    let (on, delta) = borrowed_edge(&mut g.eval, edge.arc.is_some(), [get(a)?, get(b)?, get(c)?],
        [[get(x)?, get(y)?], [get(u)?, get(v)?]], p)?;
    *winding = winding.checked_add(delta).ok_or_else(capacity_error)?;
    Ok(on)
}
