use cosmos_api::{
    ClearanceSupport, Point, RawPoint32, RoundSupport, region_connectivity, union_round_supports,
};

fn disk(x: i32, y: i32, d: u32) -> RoundSupport {
    let p = Point::try_from_i32(RawPoint32::new(x,y)).unwrap();
    RoundSupport { support: ClearanceSupport::Point(p), diameter_nm:d }
}

#[test]
fn tangent_disks_share_only_the_closed_component() {
    let r = union_round_supports(&[disk(0,0,6),disk(6,0,6)]).unwrap();
    let c = region_connectivity(&r).expect("外切盘材料相接，内部仍分离");
    assert_eq!((c.interior_count(),c.closed_count(),c.hole_count()),(2,1,0));
    assert_eq!(c.piece_count(),r.boundary_piece_count());
    let mut seen = [false;2];
    for i in 0..c.piece_count() {
        let part = c.piece(i).unwrap();
        assert_eq!((part.closed,part.complement),(0,0));
        seen[part.interior] = true;
        let (_,next) = r.boundary_piece_topology(i).unwrap();
        assert_eq!(part.interior,c.piece(next).unwrap().interior);
    }
    assert_eq!(seen,[true;2]);
    assert!(c.piece(c.piece_count()).is_none() && c.piece(usize::MAX).is_none());
}

use cosmos_api::{
    AlgebraicRegion, CancellationState, DirectedFragment, ErrorCode, ErrorStage, Region,
    RegionBooleanOperation as Op, RegionRef, boolean_round_supports, difference,
    region_connectivity_with_cancel, unite,
};

#[test]
fn tangent_holes_change_the_right_neighbor_in_one_walk() {
    let r = boolean_round_supports(&[disk(0,0,30)],&[disk(-3,0,6),disk(3,0,6)],Op::Difference).unwrap();
    let c = region_connectivity(&r).unwrap();
    assert_eq!((c.interior_count(),c.closed_count(),c.hole_count()),(1,1,2));
    assert_eq!(r.boundary_walk_count(),2);
    let mut changes = 0;
    let mut right = [false;3];
    for i in 0..c.piece_count() {
        let row = c.piece(i).unwrap();
        assert_eq!((row.interior,row.closed),(0,0));
        right[row.complement] = true;
        let (_,next) = r.boundary_piece_topology(i).unwrap();
        let other = c.piece(next).unwrap();
        changes += usize::from(row.complement != other.complement);
    }
    assert_eq!(right,[true;3]);
    assert_eq!(changes,2);
}

fn ring(x: i32, y: i32, radius: i32, d: u32) -> RoundSupport {
    let p = |x,y| Point::try_from_i32(RawPoint32::new(x,y)).unwrap();
    RoundSupport {
        support: ClearanceSupport::Circle { center:p(x,y),through:p(x+radius,y) },diameter_nm:d,
    }
}

#[test]
fn only_the_innermost_enclosing_face_receives_an_island() {
    let a = [ring(0,0,10,4),ring(0,0,5,4),disk(0,0,2)];
    for input in [a,[a[2],a[0],a[1]]] {
        let r = union_round_supports(&input).unwrap();
        let c = region_connectivity(&r).unwrap();
        assert_eq!((c.interior_count(),c.closed_count(),c.hole_count()),(3,3,2));
        assert_eq!(r.boundary_walk_count(),5);
        let mut pairs = [[false;3];3];
        for i in 0..c.piece_count() {
            let q = c.piece(i).unwrap();
            assert_eq!(q.closed,q.interior);
            pairs[q.interior][q.complement] = true;
        }
        let exterior = pairs.iter().position(|row| row[0]).unwrap();
        let big_hole = (1..3).find(|&j| pairs[exterior][j]).unwrap();
        let middle = (0..3).find(|&i| i!=exterior && pairs[i][big_hole]).unwrap();
        let center = 3-exterior-middle;
        assert_eq!(pairs[exterior][3-big_hole],false);
        assert_eq!(pairs[middle],[false,true,true]);
        assert!(!pairs[center][0] && !pairs[center][big_hole] && pairs[center][3-big_hole]);
    }
}

#[test]
fn overlapping_boxes_are_not_containment_and_a_real_seam_is_removed() {
    let inputs = [disk(0,0,20),disk(9,9,2)];
    let r = union_round_supports(&inputs).unwrap();
    let c = region_connectivity(&r).unwrap();
    assert_eq!((c.interior_count(),c.closed_count(),c.hole_count()),(2,2,0));
    let line = |y| RoundSupport {
        support: ClearanceSupport::Fragment(DirectedFragment::Segment { start:[0,y],end:[8,y] }),
        diameter_nm:4,
    };
    let united = union_round_supports(&[line(0),line(4)]).unwrap();
    let merged = region_connectivity(&united).unwrap();
    assert_eq!((merged.interior_count(),merged.closed_count(),merged.hole_count()),(1,1,0));
}

#[test]
fn ordinary_edge_partition_agrees_with_the_existing_component_table() {
    let rect = |a,b| Region::rectangle([a,a],[b,b]).unwrap();
    let outer = difference(&rect(0,30),&rect(4,26)).unwrap();
    let island = difference(&rect(8,22),&rect(12,18)).unwrap();
    let s = unite(&outer,&island).unwrap();
    let r = unite(&s,&Region::rectangle([30,30],[34,35]).unwrap()).unwrap();
    let c = region_connectivity(&r).unwrap();
    assert!(matches!(c.input(),RegionRef::Ordinary(x) if core::ptr::eq(x,&r)));
    assert_eq!((c.interior_count(),c.closed_count(),c.hole_count()),(3,2,2));
    assert_eq!(c.piece_count(),r.edge_count());
    assert_eq!(1+c.interior_count()+c.hole_count(),r.component_count());
    for i in 0..r.edge_count() {
        let a = r.edge(i).unwrap();
        let p = c.piece(i).unwrap();
        assert_eq!(a.right_component==0,p.complement==0);
        // 这个小型已知图对照逐边等价关系，不假设两种局部编号相同。
        for j in 0..i {
            let b = r.edge(j).unwrap();
            let q = c.piece(j).unwrap();
            assert_eq!(a.right_component==b.right_component,p.complement==q.complement);
            assert_eq!(a.left_component==b.left_component,p.interior==q.interior);
            if a.endpoints.iter().any(|v| b.endpoints.contains(v)) { assert_eq!(p.closed,q.closed); }
        }
    }
}

#[test]
fn compact_convex_results_keep_their_original_piece_numbers() {
    let vertices = [[0,0],[16,0],[12,12],[0,10]].map(|[x,y]| {
        Point::try_from_i32(RawPoint32::new(x,y)).unwrap()
    });
    for r in [AlgebraicRegion::offset_convex_polygon(&vertices,2).unwrap(),
              AlgebraicRegion::inset_convex_polygon(&vertices,1).unwrap()] {
        let c = region_connectivity(&r).unwrap();
        assert!(matches!(c.input(),RegionRef::Algebraic(x) if core::ptr::eq(x,&r)));
        assert_eq!(c.piece_count(),r.boundary_piece_count());
        assert_eq!((c.interior_count(),c.closed_count(),c.hole_count()),(1,1,0));
        for i in 0..c.piece_count() {
            let q = c.piece(i).unwrap();
            assert_eq!((q.interior,q.complement,q.closed),(0,0,0));
        }
    }
}

#[test]
fn empty_material_has_no_bounded_faces_and_cancellation_has_priority() {
    let empty = union_round_supports(&[]).unwrap();
    let c = region_connectivity(&empty).unwrap();
    assert_eq!((c.interior_count(),c.closed_count(),c.hole_count()),(0,0,0));
    assert_eq!(c.piece_count(),0);
    assert!(c.piece(0).is_none());
    let stop = CancellationState::new();
    stop.request_cancel();
    let e = region_connectivity_with_cancel(&empty,stop.token()).err().unwrap();
    assert_eq!((e.code,e.stage),(ErrorCode::Cancelled,Some(ErrorStage::InputValidation)));
}
