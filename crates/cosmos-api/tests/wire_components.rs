use cosmos_api::{
    ContourClosure::Open, DirectedContour, DirectedFragment as Edge, Point, RawPoint32, Region,
    RegionComponentLocation as Hit, WireSet, difference, region_connectivity, unite,
};

fn p(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x, y)).unwrap() }
fn line(start: [i32; 2], end: [i32; 2]) -> Edge { Edge::Segment { start, end } }
fn net(edges: &[Edge]) -> WireSet {
    let contours: Vec<_> = edges.iter().map(|e| DirectedContour {
        fragments: core::slice::from_ref(e), closure: Open,
    }).collect();
    WireSet::from_directed_contours(&contours).unwrap()
}
fn square(a: i32, b: i32) -> Region { Region::rectangle([a, a], [b, b]).unwrap() }
fn board() -> Region {
    let frame = difference(&square(0, 40), &square(4, 36)).unwrap();
    unite(&frame, &square(10, 16)).unwrap()
}

#[test]
fn an_island_in_a_hole_has_different_interior_and_two_exterior_labels() {
    let material = board();
    let index = region_connectivity(&material).unwrap();
    let wire = net(&[line([-4, 12], [44, 12])]);
    let map = index.partition_wire(&wire).expect("每段须对应真实开分量、闭分量或孔");
    assert_eq!(map.edge_range(0), Some(0..7));
    let cuts = [-4, 0, 4, 10, 16, 36, 40, 44];
    let places = index.locate_batch(&cuts.map(|x| p(x, 12))).unwrap();
    let mid = index.locate_batch(&[-2, 2, 6, 12, 20, 38, 42].map(|x| p(x, 12))).unwrap();
    for i in 0..7 {
        let row = map.get(i).unwrap();
        assert_eq!(row.location, mid.get(i).unwrap());
        assert_eq!(row.endpoints, [places.get(i).unwrap(), places.get(i + 1).unwrap()]);
    }
    assert_eq!(map.get(0).unwrap().location, Hit::Complement { complement: 0 });
    assert_eq!(map.get(2).unwrap().location, Hit::Complement { complement: 1 });
    assert_ne!(map.get(1).unwrap().location, map.get(3).unwrap().location);
}

use cosmos_api::{
    AlgebraicRegion, ArcDirection, CancellationState, ClearanceSupport, ErrorCode,
    RegionPointLocation as Side, RoundSupport, union_round_supports,
};

fn circle(r: i32) -> [Edge; 2] {
    let ends = [[-r, 0], [r, 0]];
    [0, 1].map(|i| Edge::Arc {
        start: ends[i], end: ends[1 - i], center: [0, 0], direction: ArcDirection::Counterclockwise,
    })
}

fn disk(diameter_nm: u32) -> AlgebraicRegion {
    union_round_supports(&[RoundSupport { support: ClearanceSupport::Point(p(0, 0)), diameter_nm }]).unwrap()
}

#[test]
fn a_touching_vertex_shares_every_incident_piece_but_not_the_two_open_interiors() {
    let material = unite(&square(-10, 0), &square(0, 10)).unwrap();
    let index = region_connectivity(&material).unwrap();
    assert_eq!((index.interior_count(), index.closed_count()), (2, 1));
    let wire = net(&[
        line([-5, -5], [5, 5]), line([-3, 3], [3, -3]), line([0, -3], [0, 3]),
    ]);
    let map = index.partition_wire(&wire).unwrap();
    let target = index.locate_batch(&[p(0, 0)]).unwrap();
    let Hit::Boundary { closed, pieces } = target.get(0).unwrap() else { panic!("相切点应在边界") };
    assert_eq!((closed, pieces.len()), (0, 4));
    let mut shared = None;
    let mut interiors = [false; 2];
    let mut counts = [0; 3];
    for i in 0..map.len() {
        let row = map.get(i).unwrap();
        counts[row.span.location as usize] += 1;
        let hits = row.endpoints.into_iter().filter_map(|point| match point {
            Hit::Boundary { closed: 0, pieces: ids } if ids.len() == 4 => Some(ids),
            _ => None,
        }).collect::<Vec<_>>();
        assert_eq!(hits, [pieces]);
        assert_eq!(*shared.get_or_insert(hits[0].as_ptr()), hits[0].as_ptr());
        if let Hit::Interior { interior, closed } = row.location {
            assert_eq!(closed, 0);
            interiors[interior] = true;
        }
    }
    assert_eq!(counts, [2, 2, 2]);
    assert_eq!(interiors, [true; 2]);
}

#[test]
fn disjoint_bridges_and_an_inner_closed_loop_use_the_correct_face_anchor() {
    let r = AlgebraicRegion::difference((&disk(24), &disk(12))).unwrap();
    let index = region_connectivity(&r).unwrap();
    let w = net(&[line([8, 0], [11, 0]), line([13, 0], [16, 0]), line([0, 0], [1, 0])]);
    let map = index.partition_wire(&w).unwrap();
    let ordinary = w.partition_by_region(&r).unwrap();
    assert!(core::ptr::eq(map.wire(), &w) && core::ptr::eq(map.connectivity(), &index));
    assert_eq!(map.len(), 3);
    let labels = index.locate_batch(&[p(0, 0), p(8, 0), p(13, 0)]).unwrap();
    let mut seen = [false; 3];
    for i in 0..map.len() {
        let row = map.get(i).unwrap();
        assert_eq!(row.span.location, ordinary.get(i).unwrap().location);
        let k = (0..3).find(|&k| labels.get(k) == Some(row.location)).unwrap();
        assert!(!seen[k]);
        seen[k] = true;
        assert_eq!(row.endpoints, [row.location; 2]);
    }
    assert_eq!(seen, [true; 3]);
    let loop_wire = net(&circle(3));
    let holes = index.partition_wire(&loop_wire).unwrap();
    assert!(!holes.is_empty());
    for i in 0..holes.len() {
        assert_eq!(holes.get(i).unwrap().location, Hit::Complement { complement: 1 });
    }
}

#[test]
fn a_hole_arc_names_its_true_piece_and_quadratic_crossings_name_the_hole() {
    let ring = AlgebraicRegion::difference((&disk(20), &disk(10))).unwrap();
    let index = region_connectivity(&ring).unwrap();
    let wall = net(&circle(5));
    let map = index.partition_wire(&wall).unwrap();
    assert!(!map.is_empty());
    for i in 0..map.len() {
        let row = map.get(i).unwrap();
        let edge = row.span.boundary.unwrap();
        assert!(!edge.same_direction);
        let adjacent = index.piece(edge.piece).unwrap();
        assert_eq!(adjacent.complement, 1);
        assert_eq!(row.location, Hit::Boundary { closed: adjacent.closed, pieces: &[edge.piece as u32] });
        for hit in row.endpoints {
            let Hit::Boundary { closed, pieces } = hit else { panic!("孔壁端点") };
            assert_eq!(closed, adjacent.closed);
            assert!(pieces.contains(&(edge.piece as u32)));
        }
    }
    let line = net(&[line([-11, 2], [11, 2])]);
    let cuts = index.partition_wire(&line).unwrap();
    assert_eq!(cuts.len(), 5);
    let middle = cuts.get(2).unwrap();
    assert_eq!(middle.location, Hit::Complement { complement: 1 });
    assert_eq!(middle.span.location, Side::Exterior);
    for hit in middle.endpoints {
        let Hit::Boundary { pieces, .. } = hit else { panic!("非整切点须落在孔壁") };
        assert_eq!(pieces.len(), 1);
        assert_eq!(index.piece(pieces[0] as usize).unwrap().complement, 1);
    }
}

#[test]
fn empty_and_cancelled_do_not_invent_components() {
    let empty = union_round_supports(&[]).unwrap();
    let index = region_connectivity(&empty).unwrap();
    let w = net(&[line([0, 0], [1, 1])]);
    let map = index.partition_wire(&w).unwrap();
    assert_eq!(map.get(0).unwrap().location, Hit::Complement { complement: 0 });
    assert!(map.get(usize::MAX).is_none() && map.edge_range(1).is_none());
    let none = net(&[]);
    assert!(index.partition_wire(&none).unwrap().is_empty());
    let token = CancellationState::new();
    token.request_cancel();
    let e = index.partition_wire_with_cancel(&none, token.token()).err().unwrap();
    assert_eq!(e.code, ErrorCode::Cancelled);
}

#[test]
fn one_closed_component_distinguishes_two_holes_even_without_crossings() {
    let holes = unite(&square(2, 8), &square(12, 18)).unwrap();
    let board = difference(&square(0, 20), &holes).unwrap();
    let index = region_connectivity(&board).unwrap();
    assert_eq!((index.closed_count(), index.hole_count()), (1, 2));
    let wire = net(&[line([3, 4], [5, 4]), line([13, 14], [15, 14])]);
    let map = index.partition_wire(&wire).unwrap();
    let targets = index.locate_batch(&[p(4, 4), p(14, 14)]).unwrap();
    assert_eq!(map.len(), 2);
    assert_ne!(targets.get(0), targets.get(1));
    for i in 0..2 {
        let row = map.get(i).unwrap();
        assert_eq!(row.location, targets.get(i).unwrap());
        assert_eq!(row.endpoints, [row.location; 2]);
    }
}
