//! 以精确坐标给出九格期望，行列依次为内部、边界、外部。
use cosmos_api::{
    Disk, Point as P, RawPoint32, Region, RegionIntersectionDimension::{self as D, Area, Curve, Empty, Point},
    RegionPointLocation::{Interior, Boundary, Exterior}, RegionRelation, relate_regions, union_disks,
};
use cosmos_api::{
    AlgebraicRegion, CancellationState, ClearanceSupport, ErrorCode, ErrorStage, RoundSupport,
    difference, intersection_dimension, relate_regions_with_cancel, union_round_supports, unite,
};

fn disk(x: i32, d: u32) -> Region {
    union_disks(&[Disk { center: P::try_from_i32(RawPoint32::new(x,0)).unwrap(), diameter_nm: d }]).unwrap()
}

fn cells(r: RegionRelation) -> [[D; 3]; 3] {
    let positions = [Interior, Boundary, Exterior];
    positions.map(|a| positions.map(|b| r.dimension(a,b)))
}

#[test]
fn internal_tangency_is_coverage_with_a_boundary_point() {
    let outer = disk(0, 11);
    let pad = disk(3, 5);
    let r = relate_regions(&outer, &pad).expect("内切时须返回完整关系");
    assert_eq!(cells(r), [[Area,Curve,Area],[Empty,Point,Curve],[Empty,Empty,Area]]);
    assert!(r.covers() && !r.contains_in_interior());
    assert!(r.intersects() && !r.touches() && !r.overlaps());
    assert_eq!(r.intersection_dimension(), Area);
}

fn rect(x: i32, y: i32, u: i32, v: i32) -> Region { Region::rectangle([x,y], [u,v]).unwrap() }

fn check_pair(a: &Region, b: &Region, rows: [[D; 3]; 3]) -> RegionRelation {
    let r = relate_regions(a,b).unwrap();
    let t = relate_regions(b,a).unwrap();
    assert_eq!(cells(r), rows);
    assert_eq!(cells(t), core::array::from_fn(|i| core::array::from_fn(|j| rows[j][i])));
    assert_eq!(r.intersection_dimension(), intersection_dimension(a,b).unwrap());
    assert_eq!(r.covers(), difference(b,a).unwrap().is_empty());
    assert_eq!(r.covered_by(), difference(a,b).unwrap().is_empty());
    assert_eq!(r.covers(), t.covered_by());
    assert_eq!(r.overlaps(), t.overlaps());
    r
}

#[test]
fn separation_tangency_overlap_and_equal_sets_have_distinct_cells() {
    let a = rect(0,0,10,10);
    for (b, expected) in [
        (rect(11,0,20,10), Empty), (rect(10,10,20,20), Point), (rect(10,1,20,9), Curve),
    ] {
        let r = check_pair(&a,&b, [[Empty,Empty,Area],[Empty,expected,Curve],[Area,Curve,Area]]);
        assert_eq!(r.intersection_dimension(), expected);
        assert_eq!(r.intersects(), expected != Empty);
        assert_eq!(r.touches(), expected != Empty);
        assert!(!r.overlaps() && !r.covers() && !r.covered_by());
    }
    let cross = check_pair(&a, &rect(4,4,12,12), [[Area,Curve,Area],[Curve,Point,Curve],[Area,Curve,Area]]);
    assert!(cross.overlaps() && !cross.touches());
    let aligned = check_pair(&a, &rect(4,0,14,10), [[Area,Curve,Area],[Curve,Curve,Curve],[Area,Curve,Area]]);
    assert!(aligned.overlaps() && !aligned.same_set());
    let both = check_pair(&a, &a, [[Area,Empty,Empty],[Empty,Curve,Empty],[Empty,Empty,Area]]);
    assert!(both.same_set() && both.covers() && both.covered_by());
    assert!(!both.overlaps() && !both.contains_in_interior());
}

#[test]
fn strict_and_flush_coverage_and_an_island_in_a_hole() {
    let a = rect(0,0,20,20);
    let hole = rect(5,5,15,15);
    let inner = check_pair(&a,&hole, [[Area,Curve,Area],[Empty,Empty,Curve],[Empty,Empty,Area]]);
    assert!(inner.contains_in_interior() && inner.covers() && !inner.covered_by());
    let flush = check_pair(&a,&rect(0,5,15,15), [[Area,Curve,Area],[Empty,Curve,Curve],[Empty,Empty,Area]]);
    assert!(flush.covers() && !flush.contains_in_interior() && !flush.overlaps());
    let ring = difference(&a,&hole).unwrap();
    let island = rect(6,6,14,14);
    let separated = check_pair(&ring,&island, [[Empty,Empty,Area],[Empty,Empty,Curve],[Area,Curve,Area]]);
    assert!(!separated.intersects());
    let wall = check_pair(&ring,&hole, [[Empty,Empty,Area],[Empty,Curve,Curve],[Area,Empty,Area]]);
    assert!(wall.touches());
    let islands = unite(&ring,&island).unwrap();
    let mixed = check_pair(&islands,&hole, [[Area,Empty,Area],[Curve,Curve,Curve],[Area,Empty,Area]]);
    assert!(mixed.overlaps());
}

#[test]
fn empty_set_laws_include_only_the_unbounded_face_for_two_empties() {
    let empty = union_disks(&[]).unwrap();
    let pad = disk(2,5);
    let both = check_pair(&empty,&empty, [[Empty;3],[Empty;3],[Empty,Empty,Area]]);
    assert!(both.same_set() && both.covers() && both.covered_by());
    assert!(!both.intersects() && !both.contains_in_interior());
    let one = check_pair(&pad,&empty, [[Empty,Empty,Area],[Empty,Empty,Curve],[Empty,Empty,Area]]);
    assert!(one.covers() && !one.covered_by() && !one.contains_in_interior());
    assert!(!one.same_set() && !one.intersects() && !one.touches());
    let none = union_round_supports(&[]).unwrap();
    assert_eq!(relate_regions(&pad,&none).unwrap(), one);
    assert_eq!(relate_regions(&none,&empty).unwrap(), both);
}

#[test]
fn non_rational_hole_shared_by_both_materials_and_mixed_inputs() {
    let p = |x,y| P::try_from_i32(RawPoint32::new(x,y)).unwrap();
    let ring = union_round_supports(&[RoundSupport {
        support: ClearanceSupport::Circle { center: p(0,0), through: p(3,3) }, diameter_nm: 2,
    }]).unwrap();
    assert!(ring.try_to_region().unwrap().is_none());
    let window = rect(-8,-8,8,8);
    let inside = relate_regions(&window,&ring).unwrap();
    let reverse = relate_regions(&ring,&window).unwrap();
    assert!(inside.contains_in_interior() && reverse.covered_by());
    assert_eq!(cells(inside), [[Area,Curve,Area],[Empty,Empty,Curve],[Empty,Empty,Area]]);
    assert_eq!(cells(reverse), [[Area,Empty,Empty],[Curve,Empty,Empty],[Area,Curve,Area]]);
    let cutout = AlgebraicRegion::difference((&window,&ring)).unwrap();
    let wall = relate_regions(&ring,&cutout).unwrap();
    assert_eq!(cells(wall), [[Empty,Empty,Area],[Empty,Curve,Empty],[Area,Curve,Area]]);
    assert_eq!(wall.intersection_dimension(), AlgebraicRegion::intersect_ordinary((&ring,&cutout)).unwrap().dimension());
    assert!(wall.touches() && !wall.covers() && !wall.covered_by());
    let restored = AlgebraicRegion::unite((&cutout,&ring)).unwrap();
    assert!(relate_regions(&window,&restored).unwrap().same_set());
    assert!(relate_regions(&ring,&ring).unwrap().same_set());
}

#[test]
fn a_cancelled_empty_query_cannot_claim_equality() {
    let empty = union_disks(&[]).unwrap();
    let state = CancellationState::new();
    state.request_cancel();
    let err = relate_regions_with_cancel(&empty,&empty,state.token()).unwrap_err();
    assert_eq!((err.code,err.stage),(ErrorCode::Cancelled,Some(ErrorStage::InputValidation)));
}
