use super::*;
use crate::{DirectedFragment, algebraic::general::offset_published_region};

#[test]
fn shared_offset_origin_and_point_limbs_are_charged_once() {
    let vertices = [[0, 0], [5, 0], [5, 5], [0, 5]];
    let contour = core::array::from_fn::<_, 4, _>(|i| DirectedFragment::Segment {
        start: vertices[i], end: vertices[(i + 1) % vertices.len()],
    });
    let cancel = CancellationToken::empty();
    let raw = crate::publish_integer_contours(&[&contour], None, cancel, 0).unwrap();
    let a = offset_published_region(&raw, 1, cancel).unwrap();
    let b = offset_published_region(&raw, 2, cancel).unwrap();
    let normal = DistanceSource::Region(&raw);
    let exact = DistanceSource::RegionPoint(raw.point(0).unwrap());
    assert_eq!(source::borrowed([normal, exact]).unwrap(), raw.borrowed_bytes().unwrap());
    assert_eq!(source::borrowed([normal, seed(&a).unwrap()]).unwrap(),
        raw.borrowed_bytes().unwrap() + size_of::<PublishedRegion>() as u64);
    let each = [Some(&a), Some(&b)];
    let seed_bytes = source::borrowed([seed(&a).unwrap(), seed(&b).unwrap()]).unwrap();
    let working_borrow = extra_borrowed(each, false).unwrap() + seed_bytes;
    assert_eq!(working_borrow, a.boundary_borrowed_bytes().unwrap() + b.boundary_borrowed_bytes().unwrap()
        + raw.borrowed_bytes().unwrap() - size_of::<PublishedRegion>() as u64);
    let working_borrow = extra_borrowed([Some(&a); 2], true).unwrap() + source::borrowed([seed(&a).unwrap(); 2]).unwrap();
    assert_eq!(working_borrow, a.borrowed_bytes().unwrap());
}
