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
