use cosmos_api::{
    BoundaryGap::*, Point, RawPoint32, Region, RoundSegment, RoundSegmentPlacement::*,
    region_connectivity, union_disks, Disk,
};

fn p([x,y]:[i32;2]) -> Point { Point::try_from_i32(RawPoint32::new(x,y)).unwrap() }

fn slot(a:[i32;2],b:[i32;2],diameter_nm:u32) -> RoundSegment {
    RoundSegment { center:[p(a),p(b)],diameter_nm }
}

#[test]
fn the_interior_normal_controls_an_exact_or_a_half_nanometre_gap() {
    let target = union_disks(&[Disk { center:p([0,0]),diameter_nm:10 }]).unwrap();
    let c = region_connectivity(&target).unwrap();
    // 法线方向 (3,4) 对着中心段内点 (6,8)，距半径 5 的圆为 5。
    let qs = [5,6,7,10,11,0].map(|d| slot([-2,14],[14,2],d));
    let out = c.round_segment_boundary_gaps(&qs,2).expect("中部到圆弧的法向距离");
    assert_eq!(out.limit_nm(),2);
    let expected = [BeyondLimit,ExactNm(2),BetweenNm { lower_nm:1 },ExactNm(0),ExactNm(0),NoPair];
    for (i,value) in expected.into_iter().enumerate() { assert_eq!(out.get(i),Some(value)); }
    assert_eq!(out.placements().get(2),Some(Disjoint));
    assert_eq!(out.placements().get(3),Some(Touches));
    assert_eq!(out.placements().get(4),Some(Straddles));
    assert_eq!(out.placements().get(5),Some(Empty));
    assert_eq!(out.get(out.placements().len()),None);
    assert_eq!(out.get(usize::MAX),None);
}

use core::cmp::Ordering::{Equal,Greater,Less};
use cosmos_api::{
    AlgebraicRegion, AlgebraicDistanceGeometry as Geo, CancellationState, ClearanceSupport,
    DirectedFragment, ErrorCode, ErrorStage, RegionConnectivity, RoundSupport,
    nearest_algebraic_points, union_round_supports,
};

fn material(s:RoundSegment) -> AlgebraicRegion {
    let [a,b] = s.center;
    let support = if a==b { ClearanceSupport::Point(a) } else {
        ClearanceSupport::Fragment(DirectedFragment::Segment { start:[a.x(),a.y()],end:[b.x(),b.y()] })
    };
    union_round_supports(&[RoundSupport { support,diameter_nm:s.diameter_nm }]).unwrap()
}

fn compare(c:&RegionConnectivity<'_>,qs:&[RoundSegment],limit:u32) {
    let report = c.round_segment_boundary_gaps(qs,limit).unwrap();
    let original = c.classify_round_segments(qs).unwrap();
    let rows = report.placements();
    assert_eq!(rows.len(),qs.len());
    for (i,&s) in qs.iter().enumerate() {
        assert_eq!(rows.get(i),original.get(i));
        assert_eq!(rows.start(i),original.start(i));
        assert_eq!(rows.end(i),original.end(i));
        let m = material(s);
        let pair = nearest_algebraic_points(Geo::Boundary(c.input()),Geo::Region(&m)).unwrap();
        let gap = report.get(i).unwrap();
        let Some(nearest) = pair else { assert_eq!(gap,NoPair); continue; };
        let cmp = |n:u32| nearest.distance_nm().compare_integer_nm(u64::from(n)).unwrap();
        match gap {
            NoPair => panic!("两侧非空"),
            ExactNm(n) => { assert!(n<=limit); assert_eq!(cmp(n),Equal); }
            BetweenNm { lower_nm:n } => {
                assert!(n<limit);
                assert_eq!((cmp(n),cmp(n+1)),(Greater,Less));
            }
            BeyondLimit => assert_eq!(cmp(limit),Greater),
        }
    }
}

#[test]
fn closed_band_holes_caps_and_crossings_match_individual_materials() {
    let board = Region::rectangle([-25,-25],[25,25]).unwrap();
    let hole = material(slot([-6,0],[6,0],8));
    let frame = AlgebraicRegion::difference((&board,&hole)).unwrap();
    let probes = [
        slot([-12,10],[12,10],3),slot([12,10],[-12,10],3),slot([8,8],[16,12],1),
        slot([0,0],[0,0],2),slot([-6,0],[6,0],8),slot([-12,0],[12,0],2),
        slot([-6,0],[6,0],7),slot([-9,7],[0,8],1),slot([-14,-10],[-14,10],4),
        slot([25,0],[26,1],1),slot([10,0],[0,8],0),slot([-12,10],[12,10],3),
    ];
    let c = region_connectivity(&frame).unwrap();
    for limit in [0,3,5,100] { compare(&c,&probes,limit); }
    let report = c.round_segment_boundary_gaps(&probes,5).unwrap();
    assert_eq!(report.get(0),Some(BetweenNm { lower_nm:4 }));
    assert_eq!(report.get(0),report.get(1));
    assert_eq!(report.get(0),report.get(11));
    assert_eq!(report.placements().get(4),Some(Touches));
    assert_eq!(report.placements().get(5),Some(Straddles));
    assert_eq!(report.get(4),Some(ExactNm(0)));
    assert_eq!(report.get(5),Some(ExactNm(0)));
}

#[test]
fn nearest_algebraic_endpoint_and_zero_length_probes_keep_their_bounds() {
    let p0 = [[0,0],[10,0],[0,10]].map(p);
    let target = AlgebraicRegion::inset_convex_polygon(&p0,1).unwrap();
    let c = region_connectivity(&target).unwrap();
    let qs = [
        slot([-4,10],[4,10],2),slot([1,10],[5,15],1),slot([12,10],[12,10],4),
        slot([2,2],[2,2],1),slot([0,3],[0,3],0),slot([1,10],[1,10],2),
    ];
    compare(&c,&qs,20);
    let report = c.round_segment_boundary_gaps(&qs,20).unwrap();
    assert_eq!(report.get(0),Some(BetweenNm { lower_nm:1 }));
    let disks = qs[2..].iter().map(|q| Disk { center:q.center[0],diameter_nm:q.diameter_nm }).collect::<Vec<_>>();
    let expected = c.disk_boundary_gaps(&disks,20).unwrap();
    for i in 0..disks.len() { assert_eq!(report.get(i+2),expected.get(i)); }
}

#[test]
fn expanded_threshold_can_exceed_u32_and_box_positions_can_exceed_i32() {
    let m = 1_000_000_000;
    let target = union_disks(&[Disk { center:p([-m,-m]),diameter_nm:1 }]).unwrap();
    let c = region_connectivity(&target).unwrap();
    let qs = [
        slot([m,m],[m-1,m],u32::MAX),slot([m,m],[m-1,m],1),
        slot([-m,m],[m,m],1),slot([m,m],[m,m],1),
    ];
    let report = c.round_segment_boundary_gaps(&qs,u32::MAX).unwrap();
    assert_eq!(report.get(0),Some(BetweenNm { lower_nm:680_943_476 }));
    assert_eq!(report.get(1),Some(BetweenNm { lower_nm:2_828_427_123 }));
    assert_eq!(report.get(2),Some(ExactNm(1_999_999_999)));
    assert_eq!(report.get(3),Some(BetweenNm { lower_nm:2_828_427_123 }));
}

#[test]
fn empty_reports_remain_bound_to_the_index_and_cancellation_keeps_its_stage() {
    let target = union_disks(&[]).unwrap();
    let c = region_connectivity(&target).unwrap();
    let report = {
        let qs = vec![slot([2,3],[4,5],1),slot([6,8],[0,0],0)];
        c.round_segment_boundary_gaps(&qs,0).unwrap()
    };
    assert_eq!((report.get(0),report.get(1)),(Some(NoPair),Some(NoPair)));
    assert_eq!(report.placements().get(0),Some(Disjoint));
    assert_eq!(report.placements().get(1),Some(Empty));
    assert_eq!(c.round_segment_boundary_gaps(&[],10).unwrap().get(0),None);
    let stop = CancellationState::new();
    stop.request_cancel();
    let e = c.round_segment_boundary_gaps_with_cancel(&[],0,stop.token()).err().unwrap();
    assert_eq!((e.code,e.stage),(ErrorCode::Cancelled,Some(ErrorStage::InputValidation)));
}
