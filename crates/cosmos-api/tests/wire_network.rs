#![forbid(unsafe_code)]

use cosmos_api::{
    ArcDirection::{self, Clockwise, Counterclockwise}, CancellationState, ContourClosure::{self, Closed, Open},
    DirectedContour, DirectedFragment::{self, Arc, Segment}, ErrorCode, IntegerSign, QuadraticBranch,
    Region, RegionComponentKind, RegionGeometry, RegionPart, RegionPoint, SourceDirection, WireCarrier, WireSet,
    symmetric_difference, unite,
};


fn line(start: [i32; 2], end: [i32; 2]) -> DirectedFragment { Segment { start, end } }
fn chain(points: &[[i32; 2]]) -> Vec<DirectedFragment> {
    points.windows(2).map(|pair| line(pair[0], pair[1])).collect()
}
fn wire(contours: &[(&[DirectedFragment], ContourClosure)]) -> WireSet {
    let contours: Vec<_> = contours.iter().map(|&(fragments, closure)| DirectedContour { fragments, closure }).collect();
    WireSet::from_directed_contours(&contours).unwrap()
}
fn circle(radius: i32, direction: ArcDirection) -> [DirectedFragment; 2] {
    let [left, right] = [[-radius, 0], [radius, 0]];
    [[left, right], [right, left]].map(|[start, end]| Arc { start, end, center: [0, 0], direction })
}
fn same(a: &Region, b: &Region) { assert!(symmetric_difference(a, b).unwrap().is_empty()); }
fn integer(point: RegionPoint<'_>) -> [i32; 2] {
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
fn parts_seam(part: &RegionPart<'_>, seam: [[i32; 2]; 2]) -> Option<[[i32; 2]; 2]> {
    for index in 0..part.edge_count() {
        let edge = part.edge(index).unwrap();
        let points = edge.endpoints.map(|point| integer(part.point(point).unwrap()));
        if points == seam || points == [seam[1], seam[0]] { return Some(points); }
    }
    None
}

#[test]
fn split_quadrilateral_keeps_internal_seam_with_opposite_piece_directions() {
    let seam = [[-7, 2], [9, 2]];
    let outline = chain(&[seam[0], [-2, -4], seam[1], [5, 7], seam[0]]);
    let diagonal = [line(seam[0], seam[1])];
    let support = wire(&[(&outline, Closed), (&diagonal, Open)]);
    let network = support.network().unwrap();
    drop(support);
    assert_eq!((network.point_count(), network.edge_count(), network.face_count()), (4, 5, 3));
    assert_eq!((0..4).map(|i| network.outgoing(i).unwrap().len()).collect::<Vec<_>>(), [3, 2, 2, 3]);
    assert_eq!(network.source(0).unwrap().closure, Closed);
    assert_eq!(network.source(4).unwrap().closure, Open);
    for half in 0..network.half_edge_count() {
        let row = network.half_edge(half).unwrap();
        let twin = network.half_edge(row.twin).unwrap();
        let next = network.half_edge(row.left_next).unwrap();
        assert_eq!(row.left_face, twin.right_face);
        assert_eq!((next.endpoints[0], next.left_face), (row.endpoints[1], row.left_face));
    }
    let bound = Region::from_directed_boundaries(&[&outline]).unwrap();
    let parts = network.polygonize().unwrap();
    assert_eq!(parts.len(), 2);
    same(&network.merge_bounded_faces().unwrap(), &bound);
    let cut = wire(&[(&[line([-9, 2], [13, 2])], Open)]);
    let split = bound.split_by_wire(&cut).unwrap();
    for family in [&parts, &split] {
        assert_eq!(family.len(), 2);
        let a = family.part(0).unwrap();
        let b = family.part(1).unwrap();
        assert_eq!((a.edge_count(), b.edge_count()), (3, 3));
        let one = parts_seam(&a, seam).unwrap();
        let other = parts_seam(&b, seam).unwrap();
        assert_eq!(one, [other[1], other[0]]);
        assert_ne!(a.face(), b.face());
    }
    let a = split.extract(0).unwrap();
    let b = split.extract(1).unwrap();
    assert_eq!(split.extract(2).err().unwrap().code, ErrorCode::ResultIndexOutOfRange);
    drop((network, parts, split, cut));
    same(&unite(&a, &b).unwrap(), &bound);
}

#[test]
fn nested_rings_enumerate_annulus_and_disk_and_keep_dangling_retraces() {
    let outer = chain(&[[0, 0], [10, 0], [10, 10], [0, 10], [0, 0]]);
    let inner = chain(&[[3, 3], [7, 3], [7, 7], [3, 7], [3, 3]]);
    let bridge = chain(&[[0, 5], [3, 5], [0, 5]]);
    let dangle = [line([10, 5], [9, 5])];
    let input = wire(&[(&outer, Closed), (&inner, Closed), (&bridge, Open), (&dangle, Open)]);
    let network = input.network().unwrap();
    drop(input);
    assert_eq!((network.contour_count(), network.source_count(), network.bounded_face_count()), (4, 11, 2));
    assert_eq!(network.source(8).unwrap().next, Some(9));
    assert_eq!(network.source(9).unwrap().previous, Some(8));
    assert_eq!(network.source(9).unwrap().next, None);
    let mut retrace = None;
    let mut split_original = 0;
    for edge in 0..network.edge_count() {
        for index in 0..network.edge(edge).unwrap().subinterval_count() {
            let row = network.subinterval(edge, index).unwrap();
            let mut origins: Vec<_> = row.sources().collect();
            origins.sort_unstable_by_key(|&(source, _)| source);
            if origins.iter().any(|&(id, _)| id == 8) {
                assert_eq!(origins, [(8, SourceDirection::Forward), (9, SourceDirection::Reverse)]);
                retrace = Some(edge);
            }
            if origins.iter().any(|&(id, _)| id == 3) { split_original += 1; }
        }
    }
    assert_eq!(split_original, 2);
    let bridge = network.half_edge(2 * retrace.unwrap()).unwrap();
    assert_eq!(bridge.left_face, bridge.right_face);
    assert_ne!(bridge.left_face, 0);
    let parts = network.polygonize().unwrap();
    assert_eq!(parts.len(), 2);
    let mut walks: Vec<_> = (0..2).map(|i| parts.part(i).unwrap().walk_count()).collect();
    walks.sort_unstable();
    assert_eq!(walks, [1, 2]);
    let with_hole = (0..2).map(|i| parts.part(i).unwrap()).find(|piece| piece.walk_count() == 2).unwrap();
    assert!((0..with_hole.component_count()).any(|i| matches!(with_hole.component(i).unwrap().kind, RegionComponentKind::Hole)));
    let annulus = network.face_region(with_hole.face()).unwrap();
    let mut reverse = inner.clone();
    reverse.reverse();
    let backwards: Vec<_> = reverse.into_iter().map(|edge| match edge {
        Segment { start, end } => line(end, start),
        _ => unreachable!(),
    }).collect();
    same(&annulus, &Region::from_directed_boundaries(&[&outer, &backwards]).unwrap());
    let disc = Region::rectangle([0, 0], [10, 10]).unwrap();
    same(&network.merge_bounded_faces().unwrap(), &disc);
    same(&unite(&parts.extract(0).unwrap(), &parts.extract(1).unwrap()).unwrap(), &disc);
}

#[test]
fn annulus_one_radial_seam_is_not_two_parts_and_opposite_seam_is() {
    let outer = circle(5, Counterclockwise);
    let inner = circle(2, Clockwise);
    let ring = Region::from_directed_boundaries(&[&outer, &inner]).unwrap();
    let a = [line([1, 0], [6, 0])];
    let b = [line([-6, 0], [-1, 0])];
    let one = ring.split_by_wire(&wire(&[(&a, Open)])).unwrap();
    assert_eq!(one.len(), 1);
    same(&one.extract(0).unwrap(), &ring);
    let two = ring.split_by_wire(&wire(&[(&a, Open), (&b, Open)])).unwrap();
    assert_eq!(two.len(), 2);
    for id in 0..2 {
        let piece = two.part(id).unwrap();
        assert_eq!((piece.walk_count(), piece.edge_count()), (1, 4));
        assert_eq!((0..piece.edge_count()).filter(|&edge| matches!(
            piece.edge(edge).unwrap().geometry, RegionGeometry::Arc { .. })).count(), 2);
    }
    same(&unite(&two.extract(0).unwrap(), &two.extract(1).unwrap()).unwrap(), &ring);
}

#[test]
fn analytic_network_and_split_keep_quadratic_intersections() {
    let rim = circle(5, Counterclockwise);
    let cap = [line([-7, 1], [7, 1])];
    let network = wire(&[(&rim, Closed), (&cap, Open)]).network().unwrap();
    assert_eq!((network.point_count(), network.bounded_face_count()), (6, 2));
    assert!((0..network.edge_count()).any(|i| matches!(network.edge(i).unwrap().carrier, WireCarrier::Circle { .. })));
    let disk = Region::from_directed_boundaries(&[&rim]).unwrap();
    let split = disk.split_by_wire(&wire(&[(&cap, Open)])).unwrap();
    let polygonized = network.polygonize().unwrap();
    for parts in [&split, &polygonized] {
        assert_eq!(parts.len(), 2);
        for id in 0..2 {
            let part = parts.part(id).unwrap();
            let mut branches = [false; 2];
            for point in 0..part.point_count() {
                if let Some((branch, value)) = part.point(point).unwrap().0[0].radical() {
                    assert_eq!((value.numerator_limbs(), value.denominator_limbs()), (&[24][..], &[1][..]));
                    branches[usize::from(matches!(branch, QuadraticBranch::Positive))] = true;
                }
            }
            assert_eq!(branches, [true, true]);
        }
    }
    same(&network.merge_bounded_faces().unwrap(), &disk);
}

#[test]
fn long_analytic_arc_does_not_publish_the_left_computational_extreme() {
    let outline = [
        Arc { start: [3, 4], end: [3, -4], center: [0, 0], direction: Counterclockwise },
        line([3, -4], [3, 4]),
    ];
    let network = wire(&[(&outline, Closed)]).network().unwrap();
    assert_eq!((network.point_count(), network.edge_count(), network.bounded_face_count()), (2, 2, 1));
    let actual = network.face_region(1).unwrap();
    let direct = Region::from_directed_boundaries(&[&outline]).unwrap();
    assert_eq!(actual.edge_count(), 2);
    drop(network);
    same(&actual, &direct);
}

#[test]
fn empty_touching_components_and_cancellation() {
    let blank = Region::from_directed_boundaries(&[]).unwrap();
    let empty = wire(&[]);
    let net = empty.network().unwrap();
    assert_eq!((net.face_count(), net.half_edge_count()), (1, 0));
    assert!(net.polygonize().unwrap().is_empty());
    assert!(net.merge_bounded_faces().unwrap().is_empty());
    let a = Region::rectangle([0, 0], [2, 2]).unwrap();
    let b = Region::rectangle([2, 2], [4, 4]).unwrap();
    let joint = unite(&a, &b).unwrap();
    assert_eq!(joint.split_by_wire(&empty).unwrap().len(), 2);
    let far = [line([5, 5], [6, 5])];
    let wire = wire(&[(&far, Open)]);
    assert!(blank.split_by_wire(&wire).unwrap().is_empty());
    let pieces = a.split_by_wire(&wire).unwrap();
    same(&pieces.extract(0).unwrap(), &a);
    let state = CancellationState::new();
    state.request_cancel();
    assert_eq!(wire.network_with_cancel(state.token()).err().unwrap().code, ErrorCode::Cancelled);
    assert_eq!(a.split_by_wire_with_cancel(&wire, state.token()).err().unwrap().code, ErrorCode::Cancelled);
    assert_eq!(net.polygonize_with_cancel(state.token()).err().unwrap().code, ErrorCode::Cancelled);
    assert_eq!(net.merge_bounded_faces_with_cancel(state.token()).err().unwrap().code, ErrorCode::Cancelled);
    assert_eq!(pieces.extract_with_cancel(0, state.token()).err().unwrap().code, ErrorCode::Cancelled);
}
