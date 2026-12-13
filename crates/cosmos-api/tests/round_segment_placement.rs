use cosmos_api::{
    Point, RawPoint32, Region, RegionComponentLocation as Loc, RoundSegment,
    RoundSegmentPlacement::*, difference, region_connectivity,
};

fn p([x,y]:[i32;2]) -> Point { Point::try_from_i32(RawPoint32::new(x,y)).unwrap() }

fn slot(a:[i32;2],b:[i32;2],diameter_nm:u32) -> RoundSegment {
    RoundSegment { center:[p(a),p(b)],diameter_nm }
}

#[test]
fn both_ends_inside_do_not_exclude_crossing_a_hole_in_the_middle() {
    let frame = difference(
        &Region::rectangle([-20,-20],[20,20]).unwrap(),
        &Region::rectangle([-3,-4],[3,4]).unwrap(),
    ).unwrap();
    let c = region_connectivity(&frame).unwrap();
    let qs = [6,5,7].map(|y| slot([-10,y],[10,y],4));
    let report = c.classify_round_segments(&qs).expect("整段相对孔壁的包覆");
    assert_eq!(report.len(),3);
    assert_eq!(report.get(0),Some(CoveredWithContact));
    assert_eq!(report.get(1),Some(Straddles));
    assert_eq!(report.get(2),Some(StrictlyInside));
    let interior = Some(Loc::Interior { interior:0,closed:0 });
    for i in 0..3 {
        assert_eq!(report.start(i),interior);
        assert_eq!(report.end(i),interior);
    }
    let trace = c.trace_round_segments(&qs).unwrap();
    assert_eq!(trace.hit_count(0),Some(3));
    assert_eq!(trace.hit_count(1),Some(3));
    assert_eq!(trace.hit_count(2),Some(0));
    for q in 0..2 {
        for k in 0..3 {
            let h = trace.hit(q,k).unwrap();
            assert_eq!(h.components.complement,1);
            assert_eq!(h.enters_interior,q==1);
            assert_eq!(c.piece(h.piece),Some(h.components));
        }
    }
}

use cosmos_api::{
    AlgebraicRegion, CancellationState, ClearanceSupport, DirectedFragment, Disk, ErrorCode, ErrorStage,
    RegionConnectivity, RoundSupport, relate_regions, union_disks, union_round_supports,
};

fn material(s:RoundSegment) -> AlgebraicRegion {
    let [a,b] = s.center;
    let support = if a==b { ClearanceSupport::Point(a) } else {
        ClearanceSupport::Fragment(DirectedFragment::Segment { start:[a.x(),a.y()],end:[b.x(),b.y()] })
    };
    union_round_supports(&[RoundSupport { support,diameter_nm:s.diameter_nm }]).unwrap()
}

fn compare(c:&RegionConnectivity<'_>,qs:&[RoundSegment]) {
    let simple = c.classify_round_segments(qs).unwrap();
    let trace = c.trace_round_segments(qs).unwrap();
    let rows = trace.placements();
    let points:Vec<_> = qs.iter().flat_map(|s| s.center).collect();
    let owners = c.locate_batch(&points).unwrap();
    assert_eq!(rows.len(),qs.len());
    for (i,&s) in qs.iter().enumerate() {
        let m = material(s);
        let rel = relate_regions(c.input(),&m).unwrap();
        let expected = if s.diameter_nm==0 { Empty }
            else if rel.contains_in_interior() { StrictlyInside }
            else if rel.covers() { CoveredWithContact }
            else if rel.touches() { Touches }
            else if !rel.intersects() { Disjoint }
            else { Straddles };
        for output in [&simple,rows] {
            assert_eq!(output.get(i),Some(expected),"{s:?}");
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
    }
    assert_eq!(trace.hit_count(qs.len()),None);
    assert_eq!(trace.hit(usize::MAX,0),None);
    assert_eq!(trace.hit(0,usize::MAX),None);
    assert_eq!(rows.get(qs.len()),None);
    assert_eq!(rows.start(usize::MAX),None);
    assert_eq!(rows.end(usize::MAX),None);
}

#[test]
fn interior_arc_normal_crossing_and_both_end_caps_use_the_whole_closed_segment() {
    let circle = union_disks(&[Disk { center:p([0,0]),diameter_nm:10 }]).unwrap();
    let outer = Region::rectangle([-50,-50],[50,50]).unwrap();
    let ring = difference(&outer,&circle).unwrap();
    let island = region_connectivity(&circle).unwrap();
    let frame = region_connectivity(&ring).unwrap();
    // 斜段最近点 (6,8) 对着非极点 (3,4)，向量沿 (3,4)。
    let qs = [
        slot([-2,14],[14,2],9),slot([-2,14],[14,2],10),slot([-2,14],[14,2],11),
        slot([14,2],[-2,14],10),slot([-14,-2],[2,-14],10),
        slot([-10,2],[10,2],1),slot([-10,-2],[10,-2],1),
        slot([-8,5],[8,5],1),slot([6,8],[20,20],10),slot([-20,-20],[-6,-8],10),
        slot([-3,0],[3,0],4),slot([-3,0],[3,0],3),slot([-3,0],[3,0],5),
        slot([-10,0],[10,0],0),slot([-10,0],[10,0],20),
    ];
    compare(&island,&qs);
    compare(&frame,&qs);
    let a = island.trace_round_segments(&qs).unwrap();
    let b = frame.classify_round_segments(&qs).unwrap();
    assert_eq!(a.placements().get(1),Some(Touches));
    assert_eq!(b.get(1),Some(CoveredWithContact));
    assert_eq!(a.hit_count(1),Some(1));
    assert_eq!(a.hit(1,0),a.hit(3,0));
    assert_eq!(a.placements().get(5),Some(Straddles));
    assert_eq!(a.placements().get(10),Some(CoveredWithContact));
    assert_eq!(b.get(10),Some(Touches));
}

#[test]
fn parallel_contact_shared_caps_and_reverse_preserve_all_hit_ids() {
    let shape = slot([-10,0],[10,0],6);
    let area = material(shape);
    let c = region_connectivity(&area).unwrap();
    let qs = [
        shape,slot([10,0],[-10,0],6),slot([-7,0],[7,0],6),
        slot([-7,6],[7,6],6),slot([-7,3],[7,3],1),
        slot([0,0],[0,9],1),slot([0,9],[0,0],1),shape,
    ];
    compare(&c,&qs);
    let trace = c.trace_round_segments(&qs).unwrap();
    for i in [0,1,7] {
        assert_eq!(trace.hit_count(i),Some(c.piece_count()));
        for k in 0..c.piece_count() {
            let row = trace.hit(i,k).unwrap();
            assert_eq!(row.piece,k);
            assert!(!row.enters_interior);
        }
    }
    assert_ne!(trace.placements().start(5),trace.placements().end(5));
    assert_eq!(trace.placements().start(5),trace.placements().end(6));
    assert_eq!(trace.placements().end(5),trace.placements().start(6));
}

#[test]
fn irrational_corners_and_a_zero_length_segment_agree_with_published_materials() {
    let triangle = [[0,0],[10,0],[0,10]].map(p);
    let a = AlgebraicRegion::inset_convex_polygon(&triangle,1).unwrap();
    let b = AlgebraicRegion::offset_convex_polygon(&triangle,1).unwrap();
    let qs = [
        slot([-1,9],[3,9],3),slot([1,10],[5,15],4),slot([1,10],[5,15],5),
        slot([1,1],[1,1],1),slot([7,4],[7,4],0),slot([6,6],[14,-2],3),
        slot([0,0],[1,1],2),slot([-1,2],[2,8],1),
    ];
    for material in [&a,&b] { compare(&region_connectivity(material).unwrap(),&qs); }
}

#[test]
fn empty_zero_extremes_and_final_result_lifetime() {
    let empty = union_disks(&[]).unwrap();
    let c = region_connectivity(&empty).unwrap();
    assert!(c.classify_round_segments(&[]).unwrap().is_empty());
    let stop = CancellationState::new();
    stop.request_cancel();
    let e = c.classify_round_segments_with_cancel(&[],stop.token()).err().unwrap();
    assert_eq!((e.code,e.stage),(ErrorCode::Cancelled,Some(ErrorStage::InputValidation)));
    let e = c.trace_round_segments_with_cancel(&[],stop.token()).err().unwrap();
    assert_eq!((e.code,e.stage),(ErrorCode::Cancelled,Some(ErrorStage::InputValidation)));
    let square = Region::rectangle([0,0],[10,10]).unwrap();
    let index = region_connectivity(&square).unwrap();
    let trace = {
        let m = 1_000_000_000;
        let qs = vec![
            slot([-m,-m],[m,m],u32::MAX),slot([-m,m],[-m,m],u32::MAX),
            slot([0,0],[10,10],0),slot([5,5],[5,5],10),
        ];
        let blank = c.trace_round_segments(&qs).unwrap();
        assert_eq!(blank.placements().get(0),Some(Disjoint));
        assert_eq!(blank.placements().get(2),Some(Empty));
        assert_eq!(blank.hit_count(0),Some(0));
        index.trace_round_segments(&qs).unwrap()
    };
    assert_eq!(trace.hit_count(0),Some(4));
    assert_eq!(trace.hit_count(1),Some(4));
    assert_eq!(trace.hit_count(2),Some(0));
    assert_eq!(trace.placements().get(3),Some(CoveredWithContact));
    assert!(matches!(trace.placements().start(2),Some(Loc::Boundary { .. })));
}
