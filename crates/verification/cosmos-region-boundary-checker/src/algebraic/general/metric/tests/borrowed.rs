use super::super::{
    AlgebraicDistanceSource::{self, Inset, Ordinary, PointView, Region}, borrowed,
    super::{erode_published_region, nearest::DistanceSource, offset_published_region, view::{AlgebraicBoundaryPieceView, AlgebraicScalarView}},
};
use crate::{DirectedFragment, error::rejected, publish_integer_contours};
use cosmos_foundation::{CancellationToken, Result};
use core::mem::size_of_val;

const CANCEL: CancellationToken<'static> = CancellationToken::empty();

fn rect([x, y]: [i32; 2], [u, v]: [i32; 2]) -> [DirectedFragment; 4] {
    let vertices = [[x, y], [u, y], [u, v], [x, v]];
    core::array::from_fn(|i| DirectedFragment::Segment {
        start: vertices[i], end: vertices[(i + 1) % vertices.len()],
    })
}

#[test]
fn actual_feature_ranges_charge_only_borrowed_owners_and_reject_the_past_end() -> Result<()> {
    use super::super::{arena::Arena, feature::Feature};
    use AlgebraicDistanceSource::{Curves, IsolatedPoints, OrdinaryIntersection, WireIntersection};
    use cosmos_foundation::ErrorCode;
    use cosmos_runtime::ResourceLedger;

    let rings = [rect([0, 0], [10, 10]), rect([20, 0], [25, 4]), rect([40, 0], [44, 4])];
    let raw = publish_integer_contours(&rings.each_ref().map(|r| r.as_slice()), None, CANCEL, 0)?;
    let r = erode_published_region(&raw, 2, false, CANCEL, 0)?;
    let same = erode_published_region(&raw, 2, false, CANCEL, 0)?;
    let (a, c, p) = (&r.area, &r.curves, &r.points);
    let area = a.borrowed_bytes()?;
    let curves = c.borrowed_bytes()?;
    let points = p.borrowed_bytes()?;
    let total = area + curves + points;
    let all = OrdinaryIntersection(a, c, p);
    let wire = WireIntersection(c, p);
    let [end, _] = ends(c.piece(0))?;
    let point = p.point(0).ok_or_else(rejected)?;
    assert_eq!((a.piece_count(), c.len(), p.len()), (4, 1, 1));
    assert_eq!(borrowed::bytes([Curves(c), PointView(end)])?, curves);
    assert_eq!(borrowed::bytes([PointView(point), IsolatedPoints(p)])?, points);
    assert_eq!(borrowed::bytes([Curves(c), IsolatedPoints(p)])?, curves + points);
    assert_eq!(borrowed::bytes([wire, wire])?, curves + points);
    for part in [Region(a), Curves(c), IsolatedPoints(p), PointView(end), PointView(point), wire, all] {
        assert_eq!(borrowed::bytes([all, part])?, total);
    }
    assert_eq!(borrowed::bytes([all, Curves(&same.curves)])?, total + same.curves.borrowed_bytes()?);
    assert_eq!(borrowed::bytes([IsolatedPoints(&same.points), wire])?,
        points + curves + same.points.borrowed_bytes()?);

    let ledger = ResourceLedger::new(total, 32_768, 4_000_000, 4_000_000)?;
    for (input, boundary, edges, n) in [
        (all, 4, 5, 6), (wire, 0, 1, 2), (Curves(c), 0, 1, 1), (IsolatedPoints(p), 0, 0, 1),
    ] {
        assert_eq!((input.area_count(), input.count()?), (boundary, n));
        let mut w = Arena::new(&ledger, CANCEL)?;
        for i in 0..n {
            assert_eq!(matches!(input.read(i, &mut w)?, Feature::Curve(_)), i < edges);
        }
        assert_eq!(input.read(n, &mut w).err().unwrap().code, ErrorCode::CandidateRejected);
    }
    ledger.seal()?;
    Ok(())
}

#[test]
fn inset_views_count_once_with_other_views_and_full_frozen_owners() -> Result<()> {
    let rings = [rect([0, 0], [10, 10]), rect([20, 0], [25, 4]), rect([40, 0], [44, 4])];
    let sheets = rings.each_ref().map(|r| r.as_slice());
    let raw = publish_integer_contours(&sheets, None, CANCEL, 0)?;
    let inset = erode_published_region(&raw, 2, false, CANCEL, 0)?;
    let source = Inset(&inset.area, &inset.curves, &inset.points);
    let [a, b] = ends(inset.area.piece_view(0))?;
    let [c, _] = ends(inset.curves.piece(0))?;
    let d = inset.points.point(0).ok_or_else(rejected)?;
    let bytes = |part: [[usize; 2]; 2]| part.into_iter().map(|[a, b]| (b - a) as u64).sum::<u64>();
    let charge = inset.area.borrowed_bytes()?
        + bytes(inset.curves.borrowed_allocation_ranges()?) + size_of_val(&inset.curves) as u64
        + bytes(inset.points.borrowed_allocation_ranges()?) + size_of_val(&inset.points) as u64;
    assert_eq!(borrowed::bytes([source; 2])?, charge);
    for point in [a, b, c, d] {
        assert_eq!(borrowed::bytes([source, PointView(point)])?, charge);
        assert_eq!(borrowed::bytes([PointView(point), source])?, charge);
    }

    // 同一轴重复与跨视图别名只借一次。三段来自互不相交的冻结页。
    let [x, y, z] = [a[0], c[0], d[0]];
    let [first, middle, last] = [x, y, z].map(|v| size_of_val(v.0.raw_words()) as u64);
    assert_eq!(borrowed::bytes([PointView([x, x]); 2])?, first);
    assert_eq!(borrowed::bytes([PointView([x, y]), PointView([y, z])])?, first + middle + last);
    Ok(())
}

fn ends(view: Option<AlgebraicBoundaryPieceView<'_>>) -> Result<[[AlgebraicScalarView<'_>; 2]; 2]> {
    match view {
        Some(AlgebraicBoundaryPieceView::Segment(edge)) => Ok(edge.endpoints),
        _ => Err(rejected()),
    }
}

#[test]
fn ordinary_point_and_retained_offset_origin_use_the_same_frozen_bytes() -> Result<()> {
    let shell = rect([0, 0], [5, 5]);
    let raw = publish_integer_contours(&[&shell], None, CANCEL, 0)?;
    let wide = offset_published_region(&raw, 1, CANCEL)?;
    let point = Ordinary(DistanceSource::RegionPoint(raw.point(0).ok_or_else(rejected)?));
    let source = Region(&wide);
    let charge = wide.borrowed_bytes()?;
    assert_eq!(borrowed::bytes([source, point])?, charge);
    assert_eq!(borrowed::bytes([source, Ordinary(DistanceSource::Region(&raw))])?, charge + size_of_val(&raw) as u64);
    let embedded = wide.general_offset_seed().ok_or_else(rejected)?;
    assert_eq!(borrowed::bytes([source, Ordinary(DistanceSource::Region(embedded))])?, charge);

    let separate = publish_integer_contours(&[&shell], None, CANCEL, 0)?;
    let point = Ordinary(DistanceSource::RegionPoint(separate.point(0).ok_or_else(rejected)?));
    let extra = borrowed::bytes([point, AlgebraicDistanceSource::Empty])?;
    assert!(extra > 0);
    assert_eq!(borrowed::bytes([source, point])?, charge + extra);
    Ok(())
}

#[test]
fn ordinary_reports_keep_their_original_boundaries_and_alias_views() -> Result<()> {
    use super::super::{arena::Arena, feature::Feature};
    use AlgebraicDistanceSource::{OrdinaryCurves, OrdinaryRegionIntersection, OrdinaryRegionPoints};
    use crate::ordinary_intersection_published_regions_with_outer_control;
    use cosmos_runtime::ResourceLedger;

    let base = rect([0, 0], [30, 4]);
    let other = [rect([0, 2], [5, 6]), rect([10, 4], [16, 8]), rect([30, 4], [32, 6])];
    let a = publish_integer_contours(&[&base], None, CANCEL, 0)?;
    let b = publish_integer_contours(&other.each_ref().map(|r| r.as_slice()), None, CANCEL, 0)?;
    let (area, curves, points) = ordinary_intersection_published_regions_with_outer_control(&a, &b, CANCEL, 0)?;
    let all = OrdinaryRegionIntersection(&area, &curves, &points);
    let whole = area.borrowed_bytes()? + curves.borrowed_bytes()? + points.borrowed_bytes()?;
    let edge = curves.curve(0).ok_or_else(rejected)?;
    let on_edge = Ordinary(DistanceSource::RegionPoint(edge.endpoints[0]));
    let point = Ordinary(DistanceSource::RegionPoint(points.point(0).ok_or_else(rejected)?));
    assert_eq!(borrowed::bytes([OrdinaryCurves(&curves), on_edge])?, curves.borrowed_bytes()?);
    assert_eq!(borrowed::bytes([point, OrdinaryRegionPoints(&points)])?, points.borrowed_bytes()?);
    for part in [Ordinary(DistanceSource::Region(&area)), OrdinaryCurves(&curves),
        OrdinaryRegionPoints(&points), point, on_edge, all] {
        assert_eq!(borrowed::bytes([part, all])?, whole);
    }
    let wide = offset_published_region(&area, 1, CANCEL)?;
    let shared = area.borrowed_bytes()? - size_of_val(&area) as u64;
    assert_eq!(borrowed::bytes([all, Region(&wide)])?, whole + wide.borrowed_bytes()? - shared);

    assert_eq!((all.area_count(), all.count()?), (4, 6));
    let ledger = ResourceLedger::new(whole, 32_768, 4_000_000, 4_000_000)?;
    {
        let mut w = Arena::new(&ledger, CANCEL)?;
        assert!(matches!(all.read(4, &mut w)?, Feature::Curve(_)));
        assert!(matches!(all.read(5, &mut w)?, Feature::Point(_)));
        assert!(all.read(6, &mut w).is_err());
    }
    ledger.seal()?;
    Ok(())
}

#[test]
fn wire_intersection_borrows_the_two_tables_and_nested_points_once() -> Result<()> {
    use AlgebraicDistanceSource::{OrdinaryWireIntersection, OrdinaryWirePoints};
    use crate::intersect_published_wire_region_ordinary;
    use cosmos_intersection::ContourClosure;
    use cosmos_support_checker::{DirectedContour, DirectedFragment as Edge, publish_integer_support};

    let base = rect([0, 0], [6, 6]);
    let r = publish_integer_contours(&[&base], None, CANCEL, 0)?;
    let edges = [
        Edge::Segment { start: [-3, 2], end: [8, 2] },
        Edge::Segment { start: [-3, 6], end: [0, 6] },
    ];
    let lines = edges.each_ref().map(|e| DirectedContour {
        fragments: core::slice::from_ref(e), closure: ContourClosure::Open,
    });
    let wire = publish_integer_support(&lines, CANCEL, 0)?;
    let (c, p) = intersect_published_wire_region_ordinary(&wire, &r, CANCEL, 0)?;
    let all = OrdinaryWireIntersection(&c, &p);
    assert_eq!((all.area_count(), c.edge_count(), p.point_count(), all.count()?), (0, 1, 1, 2));
    let bytes = c.borrowed_bytes()? + p.borrowed_bytes()?;
    let point = Ordinary(DistanceSource::WirePoint(p.point(0).ok_or_else(rejected)?));
    assert_eq!(borrowed::bytes([point, OrdinaryWirePoints(&p)])?, p.borrowed_bytes()?);
    for part in [Ordinary(DistanceSource::Wire(&c)), OrdinaryWirePoints(&p), point, all] {
        assert_eq!(borrowed::bytes([all, part])?, bytes);
    }
    Ok(())
}

#[test]
fn a_boundary_reuses_all_curve_storage_but_has_no_area_prefix() -> Result<()> {
    use super::super::{arena::Arena, feature::Feature};
    use crate::PublishedRegionRef::{Algebraic, Legacy};
    use AlgebraicDistanceSource::Boundary;
    use cosmos_runtime::ResourceLedger;

    let shell = rect([0, 0], [12, 10]);
    let r = publish_integer_contours(&[&shell], None, CANCEL, 0)?;
    let same = publish_integer_contours(&[&shell], None, CANCEL, 0)?;
    let wide = offset_published_region(&r, 2, CANCEL)?;
    let raw = Boundary(Legacy(&r));
    let curve = Boundary(Algebraic(&wide));
    let bytes = wide.borrowed_bytes()?;
    assert_eq!(borrowed::bytes([curve, Region(&wide)])?, bytes);
    assert_eq!(borrowed::bytes([curve, raw])?, bytes + size_of_val(&r) as u64);
    assert_eq!(borrowed::bytes([raw, Ordinary(DistanceSource::Region(&r))])?, r.borrowed_bytes()?);
    assert_eq!(borrowed::bytes([raw, Boundary(Legacy(&same))])?, r.borrowed_bytes()? + same.borrowed_bytes()?);
    let seed = wide.general_offset_seed().ok_or_else(rejected)?;
    assert_eq!(borrowed::bytes([curve, Boundary(Legacy(seed))])?, bytes);
    let ledger = ResourceLedger::new(bytes + size_of_val(&r) as u64, 32_768, 4_000_000, 4_000_000)?;
    for (source, n) in [(raw, r.edge_count()), (curve, wide.piece_count())] {
        assert_eq!((source.area_count(), source.count()?), (0, n));
        assert!(n > 0);
        for i in 0..n {
            let mut workspace = Arena::new(&ledger, CANCEL)?;
            assert!(matches!(source.read(i, &mut workspace)?, Feature::Curve(_)));
        }
    }
    ledger.seal()?;
    Ok(())
}
