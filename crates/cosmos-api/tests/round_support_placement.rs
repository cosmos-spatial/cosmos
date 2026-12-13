use cosmos_api::{
    ArcDirection::{self,Clockwise as Cw,Counterclockwise as Ccw}, BoundaryGap::*,
    ClearanceSupport::{self,Circle,Fragment}, DirectedFragment::{Arc,Segment}, Disk, Point, RawPoint32,
    RoundSupport, RoundSupportPlacement::*, region_connectivity, union_disks,
};

fn p([x,y]:[i32;2]) -> Point { Point::try_from_i32(RawPoint32::new(x,y)).unwrap() }
fn item(support:ClearanceSupport,diameter_nm:u32) -> RoundSupport { RoundSupport { support,diameter_nm } }
fn circle(c:[i32;2],q:[i32;2],d:u32) -> RoundSupport {
    item(Circle { center:p(c),through:p(q) },d)
}
fn arc(center:[i32;2],start:[i32;2],end:[i32;2],direction:ArcDirection,d:u32) -> RoundSupport {
    item(Fragment(Arc { center,start,end,direction }),d)
}

#[test]
fn narrow_ring_and_semicircle_leave_the_center_free_but_the_chord_does_not() {
    let pad = union_disks(&[Disk { center:p([0,0]),diameter_nm:6 }]).unwrap();
    let c = region_connectivity(&pad).unwrap();
    let qs = [
        circle([0,0],[10,0],2),arc([0,0],[10,0],[-10,0],Ccw,2),
        item(Fragment(Segment { start:[10,0],end:[-10,0] }),2),
        circle([0,0],[10,0],14),circle([0,0],[10,0],20),
        arc([0,0],[-10,0],[10,0],Cw,1),
    ];
    let report = c.round_support_boundary_gaps(&qs,7).expect("整圆取圆周，半圆保持弧");
    let trace = c.trace_round_supports(&qs).unwrap();
    let places = c.classify_round_supports(&qs).unwrap();
    let kinds = [Disjoint,Disjoint,Straddles,Touches,Straddles,Disjoint];
    let gaps = [ExactNm(6),ExactNm(6),ExactNm(0),ExactNm(0),ExactNm(0),BetweenNm { lower_nm:6 }];
    for i in 0..qs.len() {
        assert_eq!(places.get(i),Some(kinds[i]));
        assert_eq!(trace.placements().get(i),Some(kinds[i]));
        assert_eq!(report.placements().get(i),Some(kinds[i]));
        assert_eq!(report.get(i),Some(gaps[i]));
    }
    assert_eq!(trace.hit_count(0),Some(0));
    assert_eq!(trace.hit_count(3),Some(c.piece_count()));
    assert_eq!(trace.hit_count(4),Some(c.piece_count()));
    for k in 0..c.piece_count() {
        assert!(!trace.hit(3,k).unwrap().enters_interior);
        assert!(trace.hit(4,k).unwrap().enters_interior);
    }
}

use core::cmp::Ordering::{Equal,Greater,Less};
use cosmos_api::{
    AlgebraicRegion, AlgebraicDistanceGeometry as Geo, CancellationState, ErrorCode, ErrorStage,
    Region, RegionConnectivity, RoundSegment, nearest_algebraic_points, relate_regions, union_round_supports,
};

fn anchors(q:RoundSupport) -> [Point;2] {
    match q.support {
        ClearanceSupport::Point(p) | Circle { through:p,.. } => [p,p],
        Fragment(Segment { start,end } | Arc { start,end,.. }) => [p(start),p(end)],
    }
}

fn compare(c:&RegionConnectivity<'_>,qs:&[RoundSupport],limit:u32) {
    let simple = c.classify_round_supports(qs).unwrap();
    let trace = c.trace_round_supports(qs).unwrap();
    let gaps = c.round_support_boundary_gaps(qs,limit).unwrap();
    assert_eq!(gaps.limit_nm(),limit);
    let points:Vec<_> = qs.iter().copied().flat_map(anchors).collect();
    let owners = c.locate_batch(&points).unwrap();
    assert_eq!(simple.len(),qs.len());
    for (i,&s) in qs.iter().enumerate() {
        let m = union_round_supports(&[s]).unwrap();
        let rel = relate_regions(c.input(),&m).unwrap();
        let expected = if s.diameter_nm==0 { Empty }
            else if rel.contains_in_interior() { StrictlyInside }
            else if rel.covers() { CoveredWithContact }
            else if rel.touches() { Touches }
            else if !rel.intersects() { Disjoint }
            else { Straddles };
        for output in [&simple,trace.placements(),gaps.placements()] {
            assert_eq!(output.get(i),Some(expected),"第 {i} 项");
            assert_eq!(output.start(i),owners.get(2*i));
            assert_eq!(output.end(i),owners.get(2*i+1));
        }
        let n = trace.hit_count(i).unwrap();
        let hits:Vec<_> = (0..n).map(|k| trace.hit(i,k).unwrap()).collect();
        assert!(hits.windows(2).all(|w| w[0].piece<w[1].piece));
        assert!(hits.iter().all(|h| Some(h.components)==c.piece(h.piece)));
        assert_eq!(hits.iter().any(|h| h.enters_interior),expected==Straddles);
        assert_eq!(n==0,matches!(expected,Empty|StrictlyInside|Disjoint));
        assert_eq!(trace.hit(i,n),None);
        let pair = nearest_algebraic_points(Geo::Boundary(c.input()),Geo::Region(&m)).unwrap();
        let gap = gaps.get(i).unwrap();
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
    assert_eq!(gaps.get(qs.len()),None);
    assert_eq!(trace.hit_count(qs.len()),None);
    assert_eq!(trace.hit(usize::MAX,0),None);
    assert_eq!(simple.start(usize::MAX),None);
    assert_eq!(simple.end(usize::MAX),None);
}

#[test]
fn crossing_the_zero_ray_reversing_and_selecting_the_complementary_arc() {
    let pad = union_disks(&[Disk { center:p([9,0]),diameter_nm:4 }]).unwrap();
    let c = region_connectivity(&pad).unwrap();
    let minor = arc([0,0],[6,-8],[6,8],Ccw,1);
    let major = arc([0,0],[6,-8],[6,8],Cw,1);
    let qs = [
        minor,major,arc([0,0],[6,8],[6,-8],Cw,1),arc([0,0],[6,8],[6,-8],Ccw,1),
        item(Fragment(Segment { start:[6,-8],end:[6,8] }),1),
        circle([0,0],[0,-10],1),circle([0,0],[6,8],1),minor,
        item(ClearanceSupport::Point(p([9,0])),1),arc([0,0],[6,8],[6,-8],Ccw,0),
    ];
    compare(&c,&qs,12);
    let trace = c.trace_round_supports(&qs).unwrap();
    let gaps = c.round_support_boundary_gaps(&qs,1).unwrap();
    assert_eq!(trace.placements().get(0),Some(Straddles));
    assert_eq!(trace.placements().get(1),Some(Disjoint));
    assert_eq!(gaps.get(1),Some(BeyondLimit));
    assert_eq!(gaps.get(4),Some(BetweenNm { lower_nm:0 }));
    assert_eq!(gaps.get(8),Some(BeyondLimit));
    for (i,j) in [(0,2),(1,3),(0,5),(5,6),(0,7)] {
        assert_eq!(gaps.get(i),gaps.get(j));
        assert_eq!(trace.hit_count(i),trace.hit_count(j));
        for k in 0..trace.hit_count(i).unwrap() {
            assert_eq!(trace.hit(i,k),trace.hit(j,k));
        }
    }
}

#[test]
fn signed_normals_to_a_circle_and_a_clipped_algebraic_line() {
    // 外圆距圆心 15，半径 2。最近点位于方向 (3,4)，只属于右上小弧。
    let outer = union_disks(&[Disk { center:p([9,12]),diameter_nm:4 }]).unwrap();
    let c = region_connectivity(&outer).unwrap();
    let qs = [1,5,6,7,8,0].map(|d| arc([0,0],[10,0],[0,10],Ccw,d));
    compare(&c,&qs,3);
    let report = c.round_support_boundary_gaps(&qs,3).unwrap();
    let expected = [BetweenNm { lower_nm:2 },BetweenNm { lower_nm:0 },ExactNm(0),ExactNm(0),ExactNm(0),NoPair];
    for (i,gap) in expected.into_iter().enumerate() { assert_eq!(report.get(i),Some(gap)); }
    assert_eq!(report.placements().get(2),Some(Touches));
    let triangle = [[0,0],[29,0],[0,29]].map(p);
    let shape = AlgebraicRegion::inset_convex_polygon(&triangle,1).unwrap();
    let index = region_connectivity(&shape).unwrap();
    let qs = [
        arc([10,10],[14,10],[10,14],Ccw,1),arc([10,10],[14,10],[10,14],Cw,2),
        arc([10,10],[17,10],[10,17],Ccw,1),arc([0,0],[3,4],[4,3],Cw,2),
        circle([25,3],[26,5],3),circle([40,-5],[41,-3],1),
        arc([0,0],[1,0],[0,1],Ccw,2),
    ];
    compare(&index,&qs,25);
}

#[test]
fn holes_concentric_circles_and_disappearing_inner_radius() {
    let ring = union_round_supports(&[circle([0,0],[3,4],4)]).unwrap();
    let c = region_connectivity(&ring).unwrap();
    let qs = [
        circle([0,0],[5,0],4),circle([0,0],[0,5],3),circle([0,0],[0,1],4),
        circle([0,0],[-10,0],6),circle([0,0],[3,4],5),
        arc([0,0],[5,0],[0,5],Ccw,4),arc([0,0],[5,0],[0,5],Cw,4),
        arc([3,0],[6,4],[6,-4],Ccw,10),arc([3,0],[6,4],[6,-4],Ccw,11),
        arc([3,0],[6,4],[6,-4],Ccw,9),circle([3,0],[6,4],10),
        circle([8,0],[13,0],1),circle([12,0],[7,0],1),
    ];
    compare(&c,&qs,9);
    let trace = c.trace_round_supports(&qs).unwrap();
    assert_eq!(trace.hit_count(0),Some(c.piece_count()));
    for j in 0..c.piece_count() {
        let hit = trace.hit(0,j).unwrap();
        assert_eq!(hit.piece,j);
        assert!(!hit.enters_interior);
    }
    assert_eq!(trace.placements().get(0),Some(CoveredWithContact));
    assert_eq!(trace.placements().get(1),Some(StrictlyInside));
    assert_eq!(trace.placements().get(2),Some(Touches));
    assert_eq!(trace.placements().get(3),Some(Touches));
    assert_eq!(trace.placements().get(4),Some(Straddles));
}

#[test]
fn straight_inputs_match_raw_segments_and_results_outlive_input() {
    let board = Region::rectangle([-7,-5],[7,5]).unwrap();
    let c = region_connectivity(&board).unwrap();
    let (gaps,trace) = {
        let qs = vec![
            item(ClearanceSupport::Point(p([0,0])),3),
            item(Fragment(Segment { start:[-2,1],end:[3,1] }),8),
            item(Fragment(Segment { start:[-2,7],end:[3,7] }),4),
            item(Fragment(Segment { start:[3,7],end:[-2,7] }),0),
            item(Fragment(Segment { start:[-10,0],end:[10,0] }),2),
        ];
        let ordinary:Vec<_> = qs.iter().map(|&q| RoundSegment { center:anchors(q),diameter_nm:q.diameter_nm }).collect();
        let a = c.round_segment_boundary_gaps(&ordinary,7).unwrap();
        let b = c.trace_round_segments(&ordinary).unwrap();
        let gaps = c.round_support_boundary_gaps(&qs,7).unwrap();
        let trace = c.trace_round_supports(&qs).unwrap();
        for i in 0..qs.len() {
            assert_eq!(a.get(i),gaps.get(i));
            assert_eq!(a.placements().get(i),gaps.placements().get(i));
            assert_eq!(b.hit_count(i),trace.hit_count(i));
            for k in 0..b.hit_count(i).unwrap() { assert_eq!(b.hit(i,k),trace.hit(i,k)); }
        }
        (gaps,trace)
    };
    assert_eq!(trace.hit_count(4),Some(2));
    assert_eq!(gaps.get(0),Some(BetweenNm { lower_nm:3 }));
    let qs = [
        circle([0,0],[4,0],2),circle([0,0],[4,0],3),circle([0,0],[4,0],1),
        circle([7,0],[10,0],6),arc([7,0],[7,3],[7,-3],Ccw,6),
        arc([0,0],[0,5],[5,0],Cw,1),arc([0,0],[0,5],[5,0],Ccw,1),
    ];
    compare(&c,&qs,0);
    let contacts = c.trace_round_supports(&qs).unwrap();
    assert_eq!(contacts.hit_count(0),Some(2));
    assert_eq!(contacts.hit_count(1),Some(2));
    assert_eq!(contacts.hit_count(2),Some(0));
    for i in 0..2 {
        let a = contacts.hit(0,i).unwrap();
        let b = contacts.hit(1,i).unwrap();
        assert_eq!(a.piece,b.piece);
        assert!(!a.enters_interior && b.enters_interior);
    }
}

#[test]
fn full_circles_are_not_clipped_or_narrowed_to_input_coordinates() {
    let m = 1_000_000_000;
    let target = union_disks(&[Disk { center:p([-m,-m]),diameter_nm:1 }]).unwrap();
    let c = region_connectivity(&target).unwrap();
    let qs = [
        circle([-m,-m],[m,-m],1),circle([-m,-m],[m,m],1),circle([-m,-m],[m,m],u32::MAX),
        arc([-m,-m],[m,-m],[-m,m],Cw,1),
    ];
    let gaps = c.round_support_boundary_gaps(&qs,u32::MAX).unwrap();
    assert_eq!(gaps.get(0),Some(ExactNm(1_999_999_999)));
    assert_eq!(gaps.get(1),Some(BetweenNm { lower_nm:2_828_427_123 }));
    assert_eq!(gaps.get(2),Some(BetweenNm { lower_nm:680_943_476 }));
    assert_eq!(gaps.get(3),gaps.get(0));
}

#[test]
fn original_validation_order_includes_zero_width_and_empty_targets() {
    let area = union_disks(&[]).unwrap();
    let c = region_connectivity(&area).unwrap();
    assert!(c.classify_round_supports(&[]).unwrap().is_empty());
    let valid = circle([0,0],[3,4],2);
    let qs = [valid,arc([0,0],[0,1],[0,2],Ccw,0),circle([3,4],[3,4],1)];
    let errors = [
        c.classify_round_supports(&qs).err().unwrap(),
        c.trace_round_supports(&qs).err().unwrap(),
        c.round_support_boundary_gaps(&qs,2).err().unwrap(),
    ];
    for e in errors {
        assert_eq!((e.code,e.stage,e.input_index),(ErrorCode::ContractMismatch,Some(ErrorStage::InputValidation),Some(1)));
    }
    let e = c.trace_round_supports(&[valid,qs[2]]).err().unwrap();
    assert_eq!((e.code,e.input_index),(ErrorCode::ContractMismatch,Some(1)));
    let inactive = arc([0,0],[1_000_000_001,0],[1,0],Cw,0);
    let e = c.classify_round_supports(&[inactive]).err().unwrap();
    assert_eq!((e.code,e.input_index),(ErrorCode::CoordinateOutOfRange,Some(0)));
    let blank = c.round_support_boundary_gaps(&[valid],u32::MAX).unwrap();
    assert_eq!(blank.get(0),Some(NoPair));
    assert_eq!(blank.placements().get(0),Some(Disjoint));
    assert_eq!(c.trace_round_supports(&[valid]).unwrap().hit_count(0),Some(0));
    let stop = CancellationState::new();
    stop.request_cancel();
    for e in [
        c.classify_round_supports_with_cancel(&qs,stop.token()).err().unwrap(),
        c.trace_round_supports_with_cancel(&[],stop.token()).err().unwrap(),
        c.round_support_boundary_gaps_with_cancel(&[valid],0,stop.token()).err().unwrap(),
    ] {
        assert_eq!((e.code,e.stage),(ErrorCode::Cancelled,Some(ErrorStage::InputValidation)));
    }
}
