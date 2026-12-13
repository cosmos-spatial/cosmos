use cosmos_api::{
    BoundaryGap::{self,*},ClearanceSupport,Point,RawPoint32,Region,RoundSupport,
    RoundSupportPlacement::*, region_connectivity,
};

fn p([x,y]:[i32;2]) -> Point { Point::try_from_i32(RawPoint32::new(x,y)).unwrap() }
fn pad(at:[i32;2],d:u32) -> RoundSupport {
    RoundSupport { support:ClearanceSupport::Point(p(at)),diameter_nm:d }
}

#[test]
fn the_limit_selects_every_qualifying_edge_including_both_equality_edges() {
    let board = Region::rectangle([0,0],[20,20]).unwrap();
    let c = region_connectivity(&board).unwrap();
    let out = c.round_support_boundary_clearances(&[pad([4,10],2)],9).expect("同时保留三条板边");
    assert_eq!(out.limit_nm(),9);
    assert_eq!(out.placements().get(0),Some(StrictlyInside));
    assert_eq!(out.hit_count(0),Some(3));
    let mut gaps = [0;3];
    let mut last = None;
    for (i,v) in gaps.iter_mut().enumerate() {
        let h = out.hit(0,i).unwrap();
        assert_eq!(c.piece(h.piece),Some(h.components));
        assert!(!h.enters_interior);
        assert!(last.is_none_or(|prev| prev<h.piece));
        last = Some(h.piece);
        let ExactNm(n) = h.gap else { panic!("整数间距") };
        *v = n;
    }
    gaps.sort();
    assert_eq!(gaps,[3,9,9]);
    assert_eq!(out.hit(0,3),None);
    assert_eq!(out.hit_count(1),None);
    assert_eq!(out.hit(usize::MAX,usize::MAX),None);
}

use cosmos_api::{
    ArcDirection::{Clockwise as Cw,Counterclockwise as Ccw}, AlgebraicRegion, CancellationState,
    DirectedFragment::{Arc,Segment}, ErrorCode, ErrorStage, RegionConnectivity, union_round_supports,
};

fn circle(c:[i32;2],t:[i32;2],d:u32) -> RoundSupport {
    RoundSupport { support:ClearanceSupport::Circle { center:p(c),through:p(t) },diameter_nm:d }
}
fn key(gap:BoundaryGap) -> u64 {
    match gap {
        ExactNm(n) => 2*u64::from(n),
        BetweenNm { lower_nm:n } => 2*u64::from(n)+1,
        BeyondLimit|NoPair => u64::MAX,
    }
}

fn compare(c:&RegionConnectivity<'_>,qs:&[RoundSupport],limit:u32) {
    let out = c.round_support_boundary_clearances(qs,limit).unwrap();
    let base = c.trace_round_supports(qs).unwrap();
    let wide:Vec<_> = qs.iter().map(|&q| {
        if q.diameter_nm==0 { q } else { RoundSupport { diameter_nm:q.diameter_nm+2*limit,..q } }
    }).collect();
    let at_limit = c.trace_round_supports(&wide).unwrap();
    let minima = c.round_support_boundary_gaps(qs,limit).unwrap();
    for i in 0..qs.len() {
        assert_eq!(out.placements().get(i),base.placements().get(i));
        assert_eq!(out.placements().start(i),base.placements().start(i));
        assert_eq!(out.placements().end(i),base.placements().end(i));
        let n = out.hit_count(i).unwrap();
        assert_eq!(n,at_limit.hit_count(i).unwrap());
        let mut nearest = u64::MAX;
        let mut zeros = 0;
        for k in 0..n {
            let h = out.hit(i,k).unwrap();
            let expanded = at_limit.hit(i,k).unwrap();
            assert_eq!((h.piece,h.components),(expanded.piece,expanded.components));
            assert!(key(h.gap)<=2*u64::from(limit));
            if limit>0 { assert_eq!(expanded.enters_interior,h.gap!=ExactNm(limit)); }
            if h.gap==ExactNm(0) {
                let first = base.hit(i,zeros).unwrap();
                assert_eq!((h.piece,h.enters_interior),(first.piece,first.enters_interior));
                zeros+=1;
            } else { assert!(!h.enters_interior); }
            nearest = nearest.min(key(h.gap));
        }
        assert_eq!(nearest,key(minima.get(i).unwrap()));
        assert_eq!(zeros,base.hit_count(i).unwrap());
        assert_eq!(out.hit(i,n),None);
        assert_eq!(out.hit(i,usize::MAX),None);
    }
}

#[test]
fn the_first_entered_edge_does_not_mask_other_distances_or_both_sides_of_a_corner() {
    let board = Region::rectangle([0,0],[20,20]).unwrap();
    let c = region_connectivity(&board).unwrap();
    let qs = [
        pad([1,10],4),pad([1,10],3),pad([-3,-4],10),pad([10,10],0),
        pad([10,10],19),pad([10,10],20),pad([10,10],21),pad([1,10],4),
    ];
    for l in [0,1,8,9,17,18,30] { compare(&c,&qs,l); }
    let out = c.round_support_boundary_clearances(&qs,18).unwrap();
    let sorted = |q| {
        let mut v:Vec<_> = (0..out.hit_count(q).unwrap()).map(|k| {
            let h = out.hit(q,k).unwrap();
            (key(h.gap),h.enters_interior)
        }).collect();
        v.sort();
        v
    };
    assert_eq!(sorted(0),[(0,true),(16,false),(16,false),(34,false)]);
    assert_eq!(sorted(1),[(0,true),(17,false),(17,false),(35,false)]);
    assert_eq!(sorted(0),sorted(7));
    assert_eq!(out.hit_count(3),Some(0));
    for (q,expected) in [(4,(1,false)),(5,(0,false)),(6,(0,true))] {
        assert_eq!(sorted(q),[expected;4]);
    }
    let zero = c.round_support_boundary_clearances(&qs,0).unwrap();
    assert_eq!(zero.hit_count(2),Some(2));
    for k in 0..2 { assert!(!zero.hit(2,k).unwrap().enters_interior); }
}

#[test]
fn multiple_quadrants_of_one_original_edge_contribute_only_the_smallest_bound() {
    let ring = union_round_supports(&[circle([0,0],[6,8],4)]).unwrap();
    let c = region_connectivity(&ring).unwrap();
    let arc = |start,end,direction| RoundSupport {
        support:ClearanceSupport::Fragment(Arc { center:[0,0],start,end,direction }),diameter_nm:3,
    };
    let qs = [
        pad([0,0],2),pad([0,0],3),pad([3,4],2),circle([0,0],[3,4],3),
        arc([10,0],[0,10],Cw),arc([0,10],[10,0],Ccw),arc([10,0],[0,10],Ccw),
        RoundSupport { support:ClearanceSupport::Fragment(Segment { start:[-25,3],end:[25,3] }),diameter_nm:2 },
        circle([7,0],[12,0],2),circle([3,5],[4,6],4),
    ];
    for l in [0,3,7,10,11,26] { compare(&c,&qs,l); }
    let out = c.round_support_boundary_clearances(&qs,26).unwrap();
    assert_eq!(out.hit_count(0),Some(c.piece_count()));
    for k in 0..c.piece_count() {
        let h = out.hit(0,k).unwrap();
        assert_eq!(h.piece,k);
        let expected = if h.components.complement==0 { 11 } else { 7 };
        assert_eq!(h.gap,ExactNm(expected));
        assert_eq!(out.hit(1,k).unwrap().gap,BetweenNm { lower_nm:expected-1 });
        assert_eq!(out.hit(4,k),out.hit(5,k));
    }
}

#[test]
fn exact_algebraic_corners_and_large_distances_keep_their_original_index() {
    let area = AlgebraicRegion::inset_convex_polygon(&[[0,0],[10,0],[0,10]].map(p),1).unwrap();
    let c = region_connectivity(&area).unwrap();
    let qs = [pad([11,0],1),circle([10,10],[11,12],3),pad([1,1],2),pad([0,0],0)];
    compare(&c,&qs,20);
    let m = 1_000_000_000;
    let area = union_round_supports(&[pad([-m,-m],1)]).unwrap();
    let c = region_connectivity(&area).unwrap();
    let report = {
        let items = vec![pad([m,m],1),pad([m,m],u32::MAX)];
        c.round_support_boundary_clearances(&items,u32::MAX).unwrap()
    };
    for (i,min) in [(0,2_828_427_123),(1,680_943_476)] {
        assert_eq!(report.hit_count(i),Some(c.piece_count()));
        let got = (0..c.piece_count()).map(|k| key(report.hit(i,k).unwrap().gap)).min().unwrap();
        assert_eq!(got,key(BetweenNm { lower_nm:min }));
    }
}

#[test]
fn empty_rows_and_bad_inactive_inputs_keep_their_status() {
    let blank = union_round_supports(&[]).unwrap();
    let c = region_connectivity(&blank).unwrap();
    let qs = [pad([1,2],1),pad([0,0],0)];
    compare(&c,&qs,0);
    let r = c.round_support_boundary_clearances(&qs,1).unwrap();
    assert_eq!((r.hit_count(0),r.hit_count(1),r.hit_count(2)),(Some(0),Some(0),None));
    assert_eq!(r.hit(0,0),None);
    let items = [qs[0],circle([2,2],[2,2],0)];
    let e = c.round_support_boundary_clearances(&items,1).err().unwrap();
    assert_eq!((e.code,e.stage,e.input_index),(ErrorCode::ContractMismatch,Some(ErrorStage::InputValidation),Some(1)));
    assert_eq!(c.round_support_boundary_clearances(&[],2).unwrap().hit_count(0),None);
    let stop = CancellationState::new();
    stop.request_cancel();
    let e = c.round_support_boundary_clearances_with_cancel(&[],1,stop.token()).err().unwrap();
    assert_eq!((e.code,e.stage),(ErrorCode::Cancelled,Some(ErrorStage::InputValidation)));
}
