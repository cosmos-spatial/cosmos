#![forbid(unsafe_code)]
use cosmos_api::{
    CancellationState, ClearanceSupport, ErrorCode, Point, RawPoint32, Region, RegionBooleanOperation,
    RegionComponentLocation as Hit, RegionLocationReport, RegionRef, RoundSupport,
    boolean_round_supports, difference, locate_region_components, locate_region_components_with_cancel,
    region_connectivity, union_round_supports, unite,
};

fn point(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x, y)).unwrap() }

fn compare(region: RegionRef<'_>, points: &[Point]) -> RegionLocationReport {
    let index = region_connectivity(region).unwrap();
    let expected = index.locate_batch(points).unwrap();
    let result = locate_region_components(region, points).unwrap();
    assert_eq!(result.len(), points.len());
    assert_eq!(result.is_empty(), points.is_empty());
    assert_eq!(result.piece_count(), index.piece_count());
    assert_eq!(result.interior_count(), index.interior_count());
    assert_eq!(result.closed_count(), index.closed_count());
    assert_eq!(result.hole_count(), index.hole_count());
    for i in 0..result.len() { assert_eq!(result.get(i), expected.get(i)); }
    for i in 0..index.piece_count() { assert_eq!(result.piece(i), index.piece(i)); }
    assert!(result.piece(result.piece_count()).is_none() && result.piece(usize::MAX).is_none());
    assert!(result.get(points.len()).is_none() && result.get(usize::MAX).is_none());
    result
}

#[test]
fn detached_tables_keep_the_same_two_islands_touching_in_a_hole() {
    let report = {
        let square = |a,b| Region::rectangle([a,a], [b,b]).unwrap();
        let frame = difference(&square(0,40), &square(4,36)).unwrap();
        let pair = unite(&square(10,16), &square(16,22)).unwrap();
        let board = unite(&frame, &pair).unwrap();
        let points = [point(5,5),point(11,11),point(16,16),point(20,20),point(50,50),point(16,16)];
        compare((&board).into(), &points)
    };
    assert_eq!((report.interior_count(), report.closed_count(), report.hole_count()), (3,2,1));
    assert_eq!(report.get(0), Some(Hit::Complement { complement: 1 }));
    assert_eq!(report.get(4), Some(Hit::Complement { complement: 0 }));
    let Some(Hit::Interior { interior: i, closed: a }) = report.get(1) else { panic!() };
    let Some(Hit::Interior { interior: j, closed: b }) = report.get(3) else { panic!() };
    assert_ne!(i,j);
    assert_eq!(a,b);
    let Some(Hit::Boundary { closed, pieces }) = report.get(2) else { panic!() };
    assert_eq!(report.get(2), report.get(5));
    assert_eq!(closed,a);
    assert_eq!(pieces.len(), 4);
    assert!(pieces.windows(2).all(|w| w[0] < w[1]));
    for &id in pieces {
        let piece = report.piece(id as usize).unwrap();
        assert_eq!((piece.complement, piece.closed), (1,a));
        assert!(piece.interior == i || piece.interior == j);
    }
}

#[test]
fn tangent_arc_hits_survive_the_original_algebraic_material() {
    let report = {
        let disk = |x,d| RoundSupport { support: ClearanceSupport::Point(point(x,0)), diameter_nm: d };
        let board = boolean_round_supports(
            &[disk(0,30)], &[disk(-3,6), disk(3,6)], RegionBooleanOperation::Difference,
        ).unwrap();
        compare((&board).into(), &[point(-3,0), point(3,0), point(0,0), point(0,15)])
    };
    let Some(Hit::Complement { complement: x }) = report.get(0) else { panic!() };
    let Some(Hit::Complement { complement: y }) = report.get(1) else { panic!() };
    assert!(x != y && x != 0 && y != 0);
    let Some(Hit::Boundary { closed: 0, pieces }) = report.get(2) else { panic!() };
    let mut hits = [0; 3];
    for &p in pieces { hits[report.piece(p as usize).unwrap().complement] += 1; }
    assert_eq!(hits, [0,2,2]);
    assert!(matches!(report.get(3), Some(Hit::Boundary { pieces: [_], .. })));
}

#[test]
fn empty_batch_keeps_the_directory_and_empty_material_keeps_the_rows() {
    let result = compare((&Region::rectangle([0,0], [10,10]).unwrap()).into(), &[]);
    assert!(result.is_empty());
    assert_eq!((result.piece_count(), result.closed_count()), (4,1));
    assert_eq!(result.piece(0).unwrap().complement, 0);
    let empty = union_round_supports(&[]).unwrap();
    let report = compare((&empty).into(), &[point(0,0); 3]);
    assert_eq!(report.len(), 3);
    assert_eq!(report.piece_count(), 0);
    for i in 0..3 { assert_eq!(report.get(i), Some(Hit::Complement { complement: 0 })); }
    let state = CancellationState::new();
    state.request_cancel();
    let err = locate_region_components_with_cancel(&empty, &[], state.token()).err().unwrap();
    assert_eq!(err.code, ErrorCode::Cancelled);
}
