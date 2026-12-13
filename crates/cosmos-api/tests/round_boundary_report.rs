#![forbid(unsafe_code)]
use cosmos_api::{
    ArcDirection, BoundaryGap, CancellationState, ClearanceSupport, DirectedFragment, ErrorCode,
    Point, RawPoint32, Region, RegionComponentLocation as Hit, RegionRef, RoundBoundaryReport, RoundSupport,
    RoundSupportPlacement, difference, region_connectivity, trace_round_boundary, trace_round_boundary_with_cancel,
    union_round_supports, unite,
};

fn p(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x,y)).unwrap() }
fn pad(x: i32, y: i32, d: u32) -> RoundSupport {
    RoundSupport { support: ClearanceSupport::Point(p(x,y)), diameter_nm:d }
}

fn compare(region: RegionRef<'_>, items: &[RoundSupport], limit: u32) -> RoundBoundaryReport {
    let index = region_connectivity(region).unwrap();
    let expected = index.round_support_boundary_clearances(items,limit).unwrap();
    let report = trace_round_boundary(region,items,limit).unwrap();
    assert_eq!(report.len(),items.len());
    assert_eq!(report.is_empty(),items.is_empty());
    assert_eq!(report.limit_nm(),limit);
    assert_eq!(report.piece_count(),index.piece_count());
    assert_eq!(report.interior_count(),index.interior_count());
    assert_eq!(report.closed_count(),index.closed_count());
    assert_eq!(report.hole_count(),index.hole_count());
    for i in 0..report.piece_count() { assert_eq!(report.piece(i),index.piece(i)); }
    for i in 0..items.len() {
        assert_eq!(report.start(i),expected.placements().start(i));
        assert_eq!(report.end(i),expected.placements().end(i));
        assert_eq!(report.placement(i),expected.placements().get(i));
        assert_eq!(report.hit_count(i),expected.hit_count(i));
        let n = report.hit_count(i).unwrap();
        for k in 0..n {
            let r = report.hit(i,k).unwrap();
            assert_eq!(Some(r),expected.hit(i,k));
            assert_eq!(report.piece(r.piece),Some(r.components));
            if k != 0 { assert!(report.hit(i,k-1).unwrap().piece < r.piece); }
        }
        assert!(report.hit(i,n).is_none() && report.hit(i,usize::MAX).is_none());
    }
    for bad in [items.len(),usize::MAX] {
        assert!(report.start(bad).is_none() && report.end(bad).is_none());
        assert!(report.placement(bad).is_none() && report.hit_count(bad).is_none());
        assert!(report.hit(bad,0).is_none());
    }
    assert!(report.piece(usize::MAX).is_none());
    report
}

#[test]
fn detached_rows_keep_the_same_hole_and_island_and_zero_width_corner() {
    let result = {
        let square = |a,b| Region::rectangle([a,a],[b,b]).unwrap();
        let frame = difference(&square(0,40),&square(4,36)).unwrap();
        let islands = unite(&square(10,20),&square(20,30)).unwrap();
        let area = unite(&frame,&islands).unwrap();
        let items = [pad(20,20,0),pad(7,15,5),pad(7,15,6),pad(7,15,7),pad(7,15,5)];
        compare((&area).into(),&items,1)
    };
    assert_eq!(result.start(0),result.end(0));
    assert!(matches!(result.start(0),Some(Hit::Boundary { pieces:[_,_,_,_], .. })));
    assert_eq!(result.hit_count(0),Some(0));
    for i in 1..=4 {
        assert_eq!(result.start(i),Some(Hit::Complement { complement:1 }));
        assert_eq!(result.hit_count(i),Some(2));
        let a = result.hit(i,0).unwrap();
        let b = result.hit(i,1).unwrap();
        assert_ne!(a.components.closed,b.components.closed);
        for v in [a,b] {
            assert_eq!(v.components.complement,1);
            assert_eq!(v.enters_interior,i == 3);
            let want = if i == 1 || i == 4 { BoundaryGap::BetweenNm { lower_nm:0 } }
                else { BoundaryGap::ExactNm(0) };
            assert_eq!(v.gap,want);
        }
    }
}

#[test]
fn circle_arc_and_chord_keep_original_endpoints_and_the_zero_limit_matches_contact() {
    let disk = union_round_supports(&[pad(0,0,6)]).unwrap();
    let circle = |d| RoundSupport {
        support: ClearanceSupport::Circle { center:p(0,0),through:p(10,0) }, diameter_nm:d,
    };
    let items = [
        circle(14),circle(20),circle(13),
        RoundSupport { support: ClearanceSupport::Fragment(DirectedFragment::Arc {
            start:[3,0],end:[0,3],center:[0,0],direction:ArcDirection::Counterclockwise,
        }),diameter_nm:1 },
        RoundSupport { support: ClearanceSupport::Fragment(DirectedFragment::Segment {
            start:[3,0],end:[0,0],
        }),diameter_nm:1 },
    ];
    let report = compare((&disk).into(),&items,0);
    let index = region_connectivity(&disk).unwrap();
    let trace = index.trace_round_supports(&items).unwrap();
    for i in 0..items.len() {
        assert_eq!(report.hit_count(i),trace.hit_count(i));
        for k in 0..trace.hit_count(i).unwrap() {
            let got = report.hit(i,k).unwrap();
            let other = trace.hit(i,k).unwrap();
            assert_eq!((got.piece,got.enters_interior),(other.piece,other.enters_interior));
            assert_eq!(got.gap,BoundaryGap::ExactNm(0));
        }
    }
    assert_eq!(report.hit_count(0),Some(report.piece_count()));
    assert_eq!(report.placement(0),Some(RoundSupportPlacement::Touches));
    assert!(matches!(report.start(3),Some(Hit::Boundary { .. })));
    assert!(matches!(report.end(4),Some(Hit::Interior { .. })));
    let wide = compare((&disk).into(),&items,u32::MAX);
    assert_eq!(wide.hit(2,0).unwrap().gap,BoundaryGap::BetweenNm { lower_nm:0 });
}

#[test]
fn independent_empty_cases_and_cancellation() {
    let empty = union_round_supports(&[]).unwrap();
    let items = [pad(0,0,4),pad(0,0,0)];
    let report = compare((&empty).into(),&items,4);
    assert_eq!(report.placement(0),Some(RoundSupportPlacement::Disjoint));
    assert_eq!(report.placement(1),Some(RoundSupportPlacement::Empty));
    assert_eq!(report.hit_count(0),Some(0));
    assert_eq!(report.start(1),Some(Hit::Complement { complement:0 }));
    let board = Region::rectangle([0,0],[4,4]).unwrap();
    let none = compare((&board).into(),&[],0);
    assert_eq!(none.piece_count(),4);
    assert_eq!(none.piece(0).unwrap().complement,0);
    let state = CancellationState::new();
    state.request_cancel();
    let err = trace_round_boundary_with_cancel(&board,&items,1,state.token()).err().unwrap();
    assert_eq!(err.code,ErrorCode::Cancelled);
}
