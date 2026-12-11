#![forbid(unsafe_code)]

use cosmos_api::{
    ArcDirection::Counterclockwise, CancellationState, ContourClosure::{Closed, Open},
    ContourPassageKind, ContourRelationKind, DirectedContour, DirectedFragment, ErrorCode,
    IntegerSign, QuadraticBranch, SourceDirection, WireCarrier, WireIntersectionDimension,
    WirePoint, WireSet, contour_self_relation, cross_contour_relation,
};

#[path = "wireset/cost.rs"]
mod cost;

fn line(start: [i32; 2], end: [i32; 2]) -> DirectedFragment { DirectedFragment::Segment { start, end } }

fn path(points: &[[i32; 2]]) -> Vec<DirectedFragment> {
    points.windows(2).map(|pair| line(pair[0], pair[1])).collect()
}

fn arc(start: [i32; 2], end: [i32; 2]) -> DirectedFragment {
    DirectedFragment::Arc { start, end, center: [0, 0], direction: Counterclockwise }
}

fn open(fragments: &[DirectedFragment]) -> DirectedContour<'_> { DirectedContour { fragments, closure: Open } }

fn wire<const N: usize>(rows: [&[DirectedFragment]; N]) -> WireSet {
    WireSet::from_directed_contours(&rows.map(open)).unwrap()
}

fn integer_point(point: WirePoint<'_>) -> [i32; 2] {
    point.0.map(|axis| {
        assert!(axis.radical().is_none());
        let value = axis.center();
        assert_eq!(value.denominator_limbs(), &[1]);
        match (value.sign(), value.numerator_limbs()) {
            (IntegerSign::Zero, []) => 0,
            (IntegerSign::Positive, [n]) => i32::try_from(*n).unwrap(),
            (IntegerSign::Negative, [n]) => -i32::try_from(*n).unwrap(),
            _ => panic!("预期整纳米坐标"),
        }
    })
}

#[test]
fn declared_open_ring_keeps_both_end_passages_and_original_sources() {
    let ring = path(&[[0, 0], [6, 0], [0, 6], [0, 0]]);
    let closed = DirectedContour { fragments: &ring, closure: Closed };
    let a = WireSet::from_directed_contours(&[closed]).unwrap();
    let b = wire([&ring[..]]);
    assert_eq!((a.contour_count(), b.source_count()), (1, 3));
    assert_eq!((a.source(0).unwrap().previous, a.source(2).unwrap().next), (Some(2), Some(0)));
    assert_eq!((b.source(0).unwrap().previous, b.source(2).unwrap().next), (None, None));
    assert_eq!(b.source(0).unwrap().next, Some(1));
    assert!(contour_self_relation(&[closed]).unwrap().report().is_none());
    let open_report = contour_self_relation(&[open(&ring)]).unwrap().report().unwrap();
    assert_eq!(open_report.kind(), ContourRelationKind::Contact);
    let passages = open_report.passages().unwrap();
    for (kind, fragment) in [(ContourPassageKind::OpenStart, 0), (ContourPassageKind::OpenEnd, 2)] {
        let position = passages.iter().find(|passage| passage.kind() == kind).unwrap().fragment().unwrap();
        assert_eq!((position.contour(), position.fragment()), (0, fragment));
    }
    assert!(a.symmetric_difference(&b).unwrap().is_empty());
    let back = [line([6, 0], [0, 0])];
    let doubled = wire([&ring[..1], &back[..]]);
    assert_eq!((doubled.edge_count(), doubled.source_count()), (1, 2));
    let mut sources: Vec<_> = doubled.subinterval(0, 0).unwrap().sources().collect();
    sources.sort_by_key(|(index, _)| *index);
    assert_eq!(sources, [(0, SourceDirection::Forward), (1, SourceDirection::Reverse)]);
}

#[test]
fn cross_contour_query_checks_both_real_contour_identities() {
    let bow = path(&[[-3, -3], [3, 3], [-3, 3], [3, -3]]);
    let branch = [line([0, -1], [0, 1])];
    assert!(cross_contour_relation(&[open(&bow)]).unwrap().report().is_none());
    let report = cross_contour_relation(&[open(&bow), open(&branch)]).unwrap().report().unwrap();
    assert_eq!(report.kind(), ContourRelationKind::Crossing);
    let mut positions = report.passages().unwrap().map(|passage| passage.fragment().unwrap().contour());
    positions.sort();
    assert_eq!(positions, [0, 1]);

    let twice = [line([0, 0], [4, 0]), line([4, 0], [0, 0])];
    let overlap = [line([1, 0], [3, 0])];
    let cross = cross_contour_relation(&[open(&twice), open(&overlap)]).unwrap().report().unwrap();
    assert_eq!(cross.kind(), ContourRelationKind::Overlap);
    let mut positions = cross.overlap().unwrap().map(|position| position.contour());
    positions.sort();
    assert_eq!(positions, [0, 1]);
    let own = contour_self_relation(&[open(&twice), open(&overlap)]).unwrap().report().unwrap();
    assert_eq!(own.overlap().unwrap().map(|p| p.contour()), [0, 0]);
}

#[test]
fn invalid_input_and_cancellation_remain_distinct() {
    let valid = [line([0, 0], [1, 0])];
    let disconnected = [line([0, 0], [1, 0]), line([2, 0], [3, 0])];
    let unequal_arc = [arc([1, 0], [0, 2])];
    let outside = [line([1_000_000_001, 0], [1, 0])];
    for (invalid, code) in [
        (open(&[]), ErrorCode::ContractMismatch), (open(&disconnected), ErrorCode::ContractMismatch),
        (DirectedContour { fragments: &valid, closure: Closed }, ErrorCode::ContractMismatch),
        (open(&unequal_arc), ErrorCode::ContractMismatch), (open(&outside), ErrorCode::CoordinateOutOfRange),
    ] {
        let rows = [open(&valid), open(&valid), invalid];
        assert_eq!(WireSet::from_directed_contours(&rows).err().unwrap().code, code);
        assert_eq!(contour_self_relation(&rows).err().unwrap().code, code);
        assert_eq!(cross_contour_relation(&rows).err().unwrap().code, code);
    }
    let cancel = CancellationState::new();
    cancel.request_cancel();
    let a = wire([&valid[..]]);
    let token = cancel.token();
    let invalid = [open(&disconnected)];
    for error in [
        WireSet::from_directed_contours_with_cancel(&invalid, token).err().unwrap(),
        cosmos_api::contour_self_relation_with_cancel(&invalid, token).err().unwrap(),
        cosmos_api::cross_contour_relation_with_cancel(&invalid, token).err().unwrap(),
        a.unite_with_cancel(&a, token).err().unwrap(), a.intersect_with_cancel(&a, token).err().unwrap(),
        a.difference_with_cancel(&a, token).err().unwrap(), a.symmetric_difference_with_cancel(&a, token).err().unwrap(),
        a.intersect_ordinary_with_cancel(&a, token).err().unwrap(), a.intersection_dimension_with_cancel(&a, token).err().unwrap(),
    ] { assert_eq!(error.code, ErrorCode::Cancelled); }
    assert!(WireSet::from_directed_contours(&[]).unwrap().is_empty());
    assert!(cosmos_api::Region::from_directed_boundaries(&[&valid]).is_err());
}

#[test]
fn analytic_xor_and_ordinary_components_can_outlive_then_reenter() {
    const E: [i32; 2] = [2, 0];
    const N: [i32; 2] = [0, 2];
    const W: [i32; 2] = [-2, 0];
    const S: [i32; 2] = [0, -2];
    let exclusive = {
        let a = wire([&[arc(E, S)][..]]);
        let b = wire([&[arc(W, N)][..]]);
        a.symmetric_difference(&b).unwrap()
    };
    let mut endpoints: Vec<_> = (0..exclusive.edge_count()).map(|id| {
        let edge = exclusive.edge(id).unwrap();
        assert!(matches!(edge.carrier, WireCarrier::Circle { .. }));
        edge.endpoints.map(|id| integer_point(exclusive.point(id).unwrap()))
    }).collect();
    endpoints.sort();
    assert_eq!(endpoints, [[S, E], [N, W]]);
    let (curves, isolated) = {
        let a = wire([&[arc(E, W)][..], &[line([10, 0], [14, 0])][..]]);
        let b = wire([&[arc(E, N)][..], &[line([-2, 1], [2, 1])][..], &[line([12, 0], [13, 0])][..], &[line([0, 2], [1, 2])][..]]);
        let hit = a.intersect_ordinary(&b).unwrap();
        assert_eq!(a.intersection_dimension(&b).unwrap(), WireIntersectionDimension::Curve);
        assert_eq!(hit.dimension(), WireIntersectionDimension::Curve);
        assert_eq!((hit.curves().edge_count(), hit.isolated_points().point_count()), (2, 1));
        hit.into_parts()
    };
    let [x, y] = isolated.point(0).unwrap().0;
    let (branch, square) = x.radical().unwrap();
    assert!(matches!(branch, QuadraticBranch::Negative));
    assert_eq!((square.numerator_limbs(), square.denominator_limbs()), (&[3][..], &[1][..]));
    assert_eq!(y.center().numerator_limbs(), &[1]);
    drop(isolated);
    assert!(curves.intersect(&exclusive).unwrap().is_empty());
    let just_arc = curves.difference(&wire([&[line([11, 0], [15, 0])][..]])).unwrap();
    assert_eq!(just_arc.edge_count(), 1);
    assert!(matches!(just_arc.edge(0).unwrap().carrier, WireCarrier::Circle { .. }));
    let tangent = wire([&[line([-1, 2], [1, 2])][..]]);
    let touch = just_arc.intersect_ordinary(&tangent).unwrap();
    assert!(touch.curves().is_empty());
    assert_eq!(integer_point(touch.isolated_points().point(0).unwrap()), N);
}

#[test]
fn ordinary_coincident_complete_circles_keep_the_two_canonical_anchors() {
    const E: [i32; 2] = [2, 0];
    const N: [i32; 2] = [0, 2];
    const W: [i32; 2] = [-2, 0];
    const S: [i32; 2] = [0, -2];
    let along_x = [arc(E, W), arc(W, E)];
    let along_y = [arc(N, S), arc(S, N)];
    let build = |fragments: &[_]| WireSet::from_directed_contours(&[DirectedContour { fragments, closure: Closed }]).unwrap();
    let a = build(&along_x);
    let b = build(&along_y);
    let common = a.intersect_ordinary(&b).unwrap();
    assert_eq!((common.curves().point_count(), common.curves().edge_count(), common.isolated_points().point_count()), (2, 2, 0));
    assert_eq!([0, 1].map(|i| integer_point(common.curves().point(i).unwrap())), [W, E]);
    assert!(common.curves().symmetric_difference(&b).unwrap().is_empty());
}
